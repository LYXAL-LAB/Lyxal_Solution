# `lyxal_connect` — connecteurs vers les services extérieurs

Module du noyau technique de Lyxal OS (SurrealQL et Rust, licence `MIT OR Apache-2.0`) qui tient
**l'état** des liaisons entre Lyxal et les services extérieurs : catalogue de connecteurs en
paquets (opérations déclarées en JSON, cas particuliers en SurrealQL) publiables à chaud, applications OAuth, connexions par organisation, parcours
d'autorisation, réservation du renouvellement des jetons, points d'arrivée des webhooks,
déclencheurs par interrogation et boîte d'arrivée, journal chaîné. Le transport HTTP est fait par
[`lyxal_outbound`](../lyxal_outbound/README.md) ; les secrets sont dans
[`lyxal_secrets`](../lyxal_secrets/README.md), jamais dans une table de ce module (jetons OAuth de
sorte `managed_token`).

Décisions validées L1 à L48 : [`implementation_plan.md`](implementation_plan.md) (programme
« catalogue complet », validé par le CTO ; décisions L1 à L32 en annexe A ; inventaire des
services : [`CATALOGUE_INVENTAIRE.md`](CATALOGUE_INVENTAIRE.md)). Les renvois « plan §n » de ce
document et du code désignent ce plan. Ce document décrit ce qui existe après la **PR A1**
(format à grande échelle), la **PR A1 bis** (catalogue par lots, recherche sur un seul
index), la **PR A2** (adresses paramétrées, GraphQL, connexion d'application Microsoft, OAuth
2.0 du connecteur HTTP générique), la **PR A3** (compte de service Google), la **PR A4**
(points d'arrivée : adresse réaffichée, rotation du secret, vérification paramétrée, poignées de
main, abonnements du lot B), la **PR A5** (interrogation de Microsoft Graph, Stripe et Drive ;
intervalle modifiable ; reprise des suppressions chez le fournisseur), la **PR B1** (connecteurs
générés GitHub, Notion et Dropbox), la **PR B2** (connecteurs générés HubSpot, Brevo et WhatsApp
Business), la **PR B3** (connecteurs générés Qonto, Pennylane et Shopify), la **PR V1-1**
(Stripe complet, généré depuis sa spécification), la **PR V1-2** (Slack complet, Web API
générée), la **PR V1-3** (connecteur Google généré, 36 services), la **PR V1-4** (connecteur
Microsoft généré, 29 services de Graph), le **lot M1** (jeton de session, gabarit de l'en-tête
du jeton), le **lot CM1** (connecteurs Evoliz, Alma et INPI RNE), le **lot M2** (en-têtes
secrets joints à un jeton, encodage Base64 d'un en-tête composé), le **lot CM2** (connecteurs
Chorus Pro et Bridge), le **lot F1** (formats hors authentification : vérification Svix,
pagination par total, fin par page vide, refus rendu dans un succès, page suivante en adresse
relative), le **lot F2** (membre rendu d'une union GraphQL : rejets typés de Swan), le
**lot M3** (signature HTTP de chaque requête par la clé de l'application), le
**lot CM3** (connecteur Fintecture ; champs supplémentaires de la demande de jeton ; secret
client d'une application détruit à sa suppression), le
**lot C7** (connecteurs Procore et Inqom), le **lot C7 bis** (connecteurs Sendcloud, Boxtal
et Weezevent), le **lot C7 ter** (connecteurs Ringover et iAdvize ; application fermée aux
nouveaux usages avant la destruction de ses secrets), le **lot C7 quater** (hébergeurs :
connecteurs Scaleway, Infomaniak et OVHcloud), le **lot C7 quinquies** (relation client et
communication : connecteurs Agorapulse, Mailjet et Front ; corrections de sortie et de
pagination de trois connecteurs du lot C7 quater), le **lot C7 sexies** (prospection et
recherche : connecteurs lemlist et Algolia), le **lot F3** (sorties et paginations corrigées),
le **lot F4** (secrets retirés des réponses), le **lot C7 septies** (corps JSON:API du
générateur ; connecteurs Livestorm et Ankorstore), le **lot C8 a** (gestion du travail et prise
de rendez-vous : connecteurs Asana, ClickUp, Calendly, Todoist et Trello), le **lot C8 b**
(connecteurs Discord, Mailchimp, Webflow, Zoom et monday.com), le **lot C8 c** (connecteurs
Typeform, Airtable, Jotform, ActiveCampaign et QuickBooks Online ; corrections de listes de valeurs,
de textes longs et de paginations), le **lot C9 a** (connecteurs Zendesk, Twilio, MailerLite,
WooCommerce et Freshdesk ; corrections de paginations, de textes longs et de listes à plusieurs
valeurs), le **lot C10 a** (connecteurs Acuity Scheduling, Linear, Intercom, SendGrid et Box ;
portées OAuth de Zendesk), le **lot M4** (choix fermé d'hôtes par connexion : régions d'Intercom, de
SendGrid et de Typeform ; corps renvoyé avec les pages suivantes), le **lot C10 b** (connecteurs
Zoho CRM, Mailgun et Chargebee), le **lot C11 a** (connecteurs Pipedrive, Klaviyo, Figma, Grist et
PostHog), le **lot C11 b** (connecteurs Hunter, Freshservice, Baserow, Tally, Fathom et BambooHR), le
**lot C12 a** (connecteurs Cal.com, Attio, PandaDoc, Bitly et SurveyMonkey), les **environnements de
test** de quinze connecteurs (production par défaut), le **lot P1** (sept logiciels à l'adresse
saisie : portails Opendatasoft et Data Fair, Odoo, PrestaShop, Dolibarr, WordPress, Magento), le
**lot P2** (connecteurs Salesforce, Aircall, Crisp, noCRM.io, folk et Close), le **lot P3**
(connecteurs GoCardless, Mollie, PayPal, PayPlug, Stancer et Square), le **lot P4** (connecteurs
Chift, Xero, Sage Accounting, Sage Active, MyUnisoft et VosFactures), le **lot P5** (connecteurs
Jira, Confluence, GitLab, Bitbucket, Miro et Smartsheet), le **lot P6** (connecteurs Kizeo Forms,
Yuman, Synchroteam, Dashdoc, Mapotempo et Samsara), le **lot P7** (connecteurs 360Learning, Edusign,
Wedof, Dendreo et Moodle), le **lot P8** (connecteurs Welcome to the Jungle, Teamtailor, Personio,
Hibob, Recruitee et Workable), le **lot P9** (connecteurs Mews, Cloudbeds, Guesty, Hostaway et
Beds24), le **lot P10** (connecteurs Lightspeed Retail, Lightspeed Restaurant, TheFork, Innovorder et
HubRise), le **lot P11** (connecteurs Shippo, Back Market, Lengow, UPS, eBay et Colissimo), le
**lot P12** (connecteurs smsmode, La Growth Machine, systeme.io, Octopush, Batch et Customer.io), le **lot P13**
(connecteurs Avis Vérifiés, Partoo, Trustpilot, Mention, Buffer et Pinterest) et le **lot P14** (connecteurs Docusign, Dropbox
Sign, Goodflag, Universign, DocuSeal et PDFMonkey) ; la suite est dans
[`ROADMAP.md`](ROADMAP.md). Écrire ou publier un connecteur :
[`CONNECTORS.md`](CONNECTORS.md).

## Ce qui existe

| Partie | Contenu |
| :--- | :--- |
| SurrealQL (`schema/`, `functions/`, `events/`, `error/`, `seeds/`) | Tables, fonctions publiques `fn::connect_*`, événements `connect.*`, 74 codes `CONNECT_*` (`fr`, `en`), 12 permissions `connect.*`, libellés `lyxal_i18n` de l'espace `connect` (catégories, connecteurs de la V1 et leurs opérations) |
| Connecteurs (`connectors/<id>/`) | Paquets (`connector.json`, `services/*.json`, `functions/*.surql`) de la V1, enregistrés au catalogue par la release et installés à l'activation : `http` (HTTP générique), `webhook` (webhook entrant générique, réception seule), `google` (services `account`, `calendar`, `drive`, `gmail` ; compte de service avec délégation à l'échelle du domaine ; canal `watch` de l'agenda ; interrogation de l'historique Gmail, de l'agenda et des changements de Drive), `microsoft` (Microsoft Graph v1.0 généré depuis `msgraph-metadata` : 2 671 opérations dans 29 services, dont Outlook, agenda, OneDrive, SharePoint, Excel, Teams, Planner, To Do, OneNote, Entra ID, Intune et sécurité ; abonnements aux messages et à l'agenda ; interrogation du courrier, de l'agenda et de OneDrive par requête delta ; connexion d'application `client_credentials` au point de jeton de son locataire), `slack` (Web API complète générée depuis la documentation de Slack, 35 services ; Events API), `stripe` (toute l'API, générée depuis `stripe/openapi` : 552 opérations dans 38 services ; événements reçus par webhook et interrogés), et ceux du lot B
générés par `scripts/connect/generate.py` puis relus : `github` (API REST complète, 45 services ;
webhooks de dépôt et d'organisation, interrogation des notifications et des événements),
`notion` (15 services ; webhook, interrogation des pages et des sources de données), `dropbox`
(11 services, routes de contenu ; webhook, interrogation des fichiers), `hubspot` (56 services :
CRM, marketing, CMS, commerce, conversations ; interrogation des objets du CRM), `brevo`
(37 services ; webhooks `brevo_webhook`, interrogation des événements des courriels
transactionnels), `whatsapp` (WhatsApp Business, 13 services ; webhook), `qonto` (banque,
36 services ; abonnement de webhook, interrogation des transactions), `pennylane` (comptabilité,
30 services ; abonnement de webhook, interrogation des journaux de changements), `shopify` (API
GraphQL d'administration par boutique, 42 services ; abonnement de webhook par sujet) ; `test_echo` : connecteur d'essai (hôte `echo.lyxal.test`, jamais appelé chez un vrai service, installé par les essais seulement ; toutes les formes d'opérations déclarées ; un déclencheur par vérification, poignée de main et abonnement du lot B) ; `test_shop` : connecteur d'essai des adresses paramétrées et de GraphQL (boutique fictive `https://{shop}.shop.lyxal.test`, installé par les essais seulement) ; `test_auth` : connecteur d'essai des authentifications du catalogue (installation d'application GitHub, clé composée, signature AWS SigV4, jeton fixe à gabarit d'en-tête et jeton de session du lot M1, en-têtes secrets joints à un jeton du lot M2 ; hôte `api.auth.lyxal.test`, installé par les essais seulement) ; `test_openapi` : connecteur d'essai **généré** de bout en bout par `scripts/connect/generate.py` depuis une description OpenAPI 3.1 écrite pour les essais (`tests/fixtures/openapi/test_openapi.json`, hôte `api.atelier.lyxal.test`, installé par les essais seulement), avec ses réglages `generate.toml` et son rapport `coverage.md` ; `test_region` : connecteur d'essai du choix fermé d'hôtes par région (hôtes fictifs `*.region.lyxal.com.test`, installé par les essais seulement) |
| Rust (`src/`) | `address` (gabarits d'adresses), `composite` (clé composée, en-têtes secrets joints à un jeton, encodage d'un en-tête composé et région AWS), `session` (gabarit de l'en-tête du jeton, appel de connexion d'un jeton de session), `ConnectStore`, `ConnectorPackage`, `ConnectorChecker`, `PackageRegistry`, `DefinitionInstaller`, `ConnectorRunner`, `RequestDescription`, `Schemes`, `ConnectClient` (exécution), `Catalog`, encodeurs de corps, `OAuthFlow`, `TokenSource`, `Connections`, `RefreshHandler`, `WebhookReceiver`, `Webhooks`, `subscriptions`, `WebhookRenewHandler`, `Triggers`, `PollHandler`, `ConnectMetrics`, `UsageLedger`, `UsageWorker`, `ConnectHealthCheck`, `ConnectModule`, binaire `lyxal-connect-check` |
| Outils | `scripts/connect/generate.py` : paquet d'un connecteur généré depuis OpenAPI 3.0 / 3.1 ou Swagger 2.0 (réglages `connectors/<id>/generate.toml`, cas enregistrés, rapport `coverage.md` à relire, noms stables, versions et écarts à la régénération ; hors exécution, sans réseau ni traduction) ; `scripts/connect/glossaire.toml` : glossaire des libellés français |
| CI | `scripts/ci/check_connectors.py` (paquets de connecteurs, fichiers SurrealQL refusés, liste blanche du Core ; connecteurs générés : génération reproduite, points à relire cochés, libellés français écrits, un cas enregistré par opération) ; essais du générateur `scripts/connect/tests/test_generate.py` ; banc SurrealQL `tests/**/*.test.surql` ; essais Rust `tests/it/` |

Hébergé par `lyxal-server` (`apps/lyxal-server/src/modules/connect.rs`, routes
`apps/lyxal-server/src/http/connect.rs`, section `[connect]`) : parcours OAuth (compte extérieur
lu par « qui suis-je » si besoin), connexions par clé activées par leur opération d'essai, essai
d'une connexion, installation d'un connecteur à sa première connexion, publication à chaud d'un
connecteur (paquet en JSON), révocation, suppression, points d'arrivée
des webhooks (`/api/v1/connect/endpoints`, adresse réaffichée `…/{id}/url`, rotation du secret
`…/{id}/rotate`) et réception (`POST` et `GET /api/v1/connect/webhooks/<clé>`, sans session), abonnements d'interrogation (`/api/v1/connect/triggers`), tâches `connect.refresh`,
`connect.webhook_renew`, `connect.poll`, `connect.purge` et `connect.catalog_install`, sonde,
mesures du nœud dans `GET /metrics` (section `connect`) et worker `lyxal_connect:connect.usage_flush`
(compteurs par organisation) ; exécution
des opérations pour les autres modules (`ConnectHost::client`, contrat Rust
`ConnectClient::execute`).

### Tables (toutes `TYPE NORMAL SCHEMAFULL`, sans secret)

| Table | Rôle |
| :--- | :--- |
| `connect_settings` | Réglages de l'installation (`connect_settings:installation`), surchargés par organisation : connecteurs permis et désactivés, hôtes du connecteur HTTP générique, taille d'un webhook, conservation de la boîte d'arrivée, marge et abandon du renouvellement, qui crée une connexion, conservation des compteurs d'utilisation (`usage_retention_days`, installation seulement, 30 à 3 650 jours, 400 par défaut) |
| `connect_package` | Catalogue publié : une ligne `[connecteur, version]` par paquet connu (release embarquée ou publication à chaud) : empreinte, liasse compressée en Base64 (`bundle`, lisible par `connect.installation.manage` seulement), en-tête, résumé des services, nombre d'opérations, origine, auteur ; rien d'installé |
| `connect_operation` | Opérations d'un paquet, une ligne `[connecteur, version, opération]` : service, effet, portées, libellés `fr` et `en`, schéma d'entrée ; déclaration complète (`declaration`, écrite à l'installation) ; `listed` (version la plus récente de la majeure : cherchable) ; texte de recherche `search` (français et anglais réunis, un index plein texte BM25, analyseur `connect_search` : racines `snowball(french)` puis `snowball(english)`) ; lignes d'un paquet écrites par une instruction `INSERT` |
| `connect_definition` | Versions installées, une ligne `[connecteur, version]` : empreinte du paquet, liasse (lisible par `connect.installation.manage` seulement), fonctions propres définies, en-tête, services, nombre d'opérations, portées connues, origine (`release`, `publication`), auteur, état (`in_service`, `superseded`) ; une seule version en service par majeure (`service_key` unique) ; texte de recherche `search` (même analyseur) |
| `connect_catalog`, `connect_catalog_entry` | Annonce de la release : nombre de paquets, catalogue réduit (essais), instant ; un paquet attendu par ligne avec l'empreinte de sa liasse et son état (`pending`, `registered`, `refused` et code du refus) ; écrites par la session système seulement |
| `connect_publication` | Jeton d'une installation (60 s pour une personne, 5 minutes pour un paquet de la release installé par la session système ; usage unique, lié au connecteur, à la version et à l'empreinte) |
| `connect_app` | Applications OAuth de l'installation ou d'une organisation : identifiant du client, chemin du secret client ; application propre à une connexion du connecteur HTTP générique (`dedicated` : adresses saisies dans `settings`, fixées à la création, une seule connexion, supprimée avec elle) |
| `connect_connection` | Connexions : organisation, connecteur et majeure, moyen d'authentification, application, propriétaire, visibilité (`private`, `organization`, `roles`), compte extérieur (unique par organisation et connecteur), configuration, valeurs des étiquettes d'adresse (`address` : `config` et `token`, fixées à la création), compte de service (`service_account` : adresse, identifiant de la clé, utilisateur incarné, fixé à la création ; jamais la clé), portées, chemin du secret, état, santé et réservation du renouvellement, garde du jeton d'une connexion supprimée qui a des suppressions chez le fournisseur à reprendre (`cleanup_until`, 7 jours au plus) |
| `connect_oauth_session` | Parcours d'autorisation (10 min, usage unique) ; valeurs des étiquettes d'adresse `config` saisies au début (`address`) et configuration non secrète d'une nouvelle connexion (`config`) ; empreinte du `state`, vérificateur PKCE et empreinte du témoin de navigateur illisibles (`FOR select NONE`) |
| `connect_webhook` | Points d'arrivée : empreinte de la clé de l'adresse (illisible), connexion, application ou seule organisation (connecteur de réception seule), schéma de vérification, chemin du secret de signature, configuration du déclencheur (`config`), abonnement chez le fournisseur (`subscription_id`, `subscription_resource`, échéance, renouvellement, demande du fournisseur `renew_requested_at`), destruction du secret (`secret_destroyed_at`), rotation (chemin de l'ancien secret `previous_secret_path` accepté jusqu'à `previous_valid_until`, rotation en attente `rotation` : chemin du nouveau secret, chevauchement, auteur, demande ; rang `rotations`), bascule à issue inconnue chez le fournisseur (`rotation_unsettled_at`, compteur `rotations_unsettled`), réaffichages de l'adresse (`url_reveals`, `url_revealed_at`), secret reçu à la poignée de main (`secret_learned_at`, posé après le rangement) et réservation de son rangement (`secret_learning` : jeton et échéance), abonné |
| `connect_poll_state` | Abonnements d'interrogation : connexion, déclencheur `polling`, configuration (et son empreinte : un abonnement par connexion, déclencheur et configuration), déduplication déclarée, intervalle, curseur du fournisseur, page suivante d'une passe inachevée, premier passage fait (`primed_at`), repère d'horodatage des passes terminées (`high_water`) et plus grand horodatage de la passe en cours (`pass_high_water`), prochaine passe, échecs de suite, dernier lot signalé (source de `connect.trigger.items`), curseurs repris, réservation à génération (`claim_*`), abonné, auteur ; écrit par la session système seulement après sa création |
| `connect_poll_seen` | Clés d'éléments déjà vues par un abonnement d'interrogation, une ligne par clé, identifiant `[abonnement, clé]` (lue et écrite par identifiant, sans index) : toutes les clés de la borne du curseur, y compris l'existant du premier passage, jamais signalé ; aucune donnée de l'élément ; `seen_at` rafraîchi au plus une fois par jour tant que le service rend encore la clé ; purgée par `connect.purge` quand le service ne la rend plus depuis 7 jours de passes réussies, ou avec son abonnement ; session système seulement |
| `connect_remote_cleanup` | Suppressions chez le fournisseur restées en échec au retrait d'un point d'arrivée ou à la suppression d'une connexion (PR A5) : connexion dont le jeton sert, point retiré, schéma d'abonnement et données gardées du déclencheur (sans secret), configuration du point, identifiant et ressource de l'abonnement chez le fournisseur, ancien abonnement d'une rotation, essais, prochain essai (recul exponentiel), échéance (7 jours), dernier code, réservation à génération ; une ligne n'existe que tant que la suppression reste à faire ; écrite par la session système seulement, lisible par `connect.webhook.manage` |
| `connect_usage_batch` | Lots de compteurs déjà ajoutés (PR A6) : identifiant du lot tiré par le nœud, instant, nombre de cumuls ; inscrit par `fn::connect_usage_flush` dans la même transaction que les ajouts (lot renvoyé après une réponse perdue : rien d'ajouté), gardé 7 jours ; aucun accès d'un utilisateur |
| `connect_usage` | Compteurs d'utilisation par jour (UTC), organisation, connexion et service (PR A6) : clé `[organisation, jour, connexion, service]` (`""` : appel refusé avant la préparation), connecteur, appels réussis, refusés et en échec, octets envoyés et reçus ; écrite par la session système seulement (`fn::connect_usage_flush`), lisible par `connect.audit.read`, gardée 400 jours (réglable) ; aucune donnée personnelle |
| `connect_inbox` | Messages reçus et vérifiés, et éléments trouvés par interrogation, une fois chacun (`[source, identifiant chez le fournisseur]` unique ; source : le point d'arrivée `webhook` ou l'abonnement d'interrogation `poll`), corps (un élément d'un lot, ou les données de l'élément) et en-têtes déclarés par le déclencheur (`headers`), gardés 7 jours |
| `connect_audit`, `connect_audit_head` | Journal chaîné par portée (`fn::security_audit_entry`) |

### Fonctions publiques

| Domaine | Fonctions |
| :--- | :--- |
| Réglages | `connect_settings_get`, `_set` |
| Catalogue | `connect_definition_list` (dont la recherche plein texte : `query`), `_get`, `_operation_get`, `_enable` (dit `install_required` quand le paquet le plus récent n'est pas en service), `_disable`, `_versions`, `_source_get` (liasse) ; `connect_package_list` (paquets publiés, curseur), `_get` ; `connect_operation_search` (recherche plein texte des opérations listées, par pertinence BM25 parmi les 500 premières trouvées ; `partial` au-delà) |
| Catalogue de la release | `connect_catalog_announce` (session système, hook `install` : paquets attendus et lancement de `connect.catalog_install` dans la même transaction, rejouable), `_status` (avancement, paquets en attente et refusés ; `connect.installation.manage`), `_refuse` (session système) ; `connect_package_list` et `connect_operation_search` rendent `catalog` (`{ state : registering, ready ou failed, registered, refused, total }`) |
| Publication | `connect_package_register` (session système : enregistrement au catalogue, rejouable ; solde l'annonce), `connect_definition_publish_begin`, `connect_operations_register` et `connect_definition_register` (session système, dans la transaction d'installation), `_publish_fail` |
| Applications | `connect_app_create`, `_update`, `_get`, `_list`, `_disable`, `_delete` (rend `{ app }`), `_resolve` ; session système : `_signing_key_stored`, `_signing_key_destroy`, `_secret_destroy` (secret client détruit avant la suppression) |
| Connexions | `connect_connection_create`, `_activate`, `_get`, `_list`, `_update`, `_revoke`, `_delete` (rejouable tant que le secret n'est pas détruit), `_secret_destroy` (session système), `_test_record`, `_usable_list` |
| Autorisation | `connect_oauth_begin`, `_consume`, `_complete`, `_fail` |
| Exécution | `connect_operation_prepare` (dont l'essai d'une connexion : `test`, et la clé d'idempotence de l'appelant), `connect_usage_touch` |
| Renouvellement | `connect_refresh_claim`, `_extend`, `_complete` (écrit le nouveau jeton ; session système), `_fail`, `_release` (réservation libérée sans issue : jeton remplacé entre-temps), `_due` |
| Webhooks | `connect_webhook_create` (connexion, application, ou connecteur de réception seule ; configuration validée par le schéma du déclencheur ; portées), `_get`, `_list`, `_delete`, `_resolve`, `_call_prepare` (contexte du cycle de vie d'un abonnement, au nom de l'auteur ; `teardown` : suppression chez le fournisseur pendant la suppression d'une connexion ; session système), `_lifecycle` (renouvellement demandé par le fournisseur ; session système), `_renew_due`, `_renewed`, `_secret_destroy` (destruction aussitôt du secret de signature ; session système), `_teardown_list` (abonnements chez le fournisseur d'une connexion supprimée ; session système), `_remote_delete_record` (issue d'une suppression chez le fournisseur au journal ; session système), `_url_reveal` (adresse réaffichée : réaffichage compté et journalisé ; droit `connect.webhook.manage`), `_rotate_begin` (rotation du secret demandée ; même droit), `_rotate_remote_mark` (envoi du nouveau secret à un abonnement modifié en place marqué), `_rotate_commit` (dont bascule à issue inconnue), `_rotate_abort`, `_rotate_finish` (bascule, abandon, fin du chevauchement ; session système), `_rotate_settled` (issue confirmée ; session système ou `connect.worker`), `_previous_due` et `_previous_removed` (ancien abonnement recréé par une rotation, supprimé chez le fournisseur à la fin du chevauchement : liste due, issue notée, essais comptés et abandon ; session système), `_secret_learn` (secret reçu à la poignée de main : réservation à échéance, confirmation, levée ; session système), `_remote_delete_record` (avec `retry` : un échec au retrait d'un point ou à la suppression d'une connexion ouvre une reprise) ; `connect_inbox_record` (routage d'un webhook d'application par `route_key`, en-têtes gardés), `_list` (dont `poll`), `_get`, `_ack` |
| Interrogation | `connect_trigger_subscribe` (droit `connect.webhook.manage`, au nom d'une personne qui peut utiliser la connexion), `_update` (intervalle modifié, prochaine passe recalculée ; même droit), `_unsubscribe`, `_list` ; `connect_poll_claim` (réservation à génération, un abonnement à la fois par la tâche, `since` : abonnements déjà réservés pendant l'exécution écartés ; session système), `connect_poll_commit` (page d'une passe : déduplication, boîte d'arrivée, lot signalé, curseur, garde de génération ; session système) |
| Reprise des suppressions | `connect_remote_cleanup_due` (abandon à l'échéance, connexions au jeton gardé à finir), `_claim` (une reprise due réservée sous bail à génération juste avant son appel, avec le contexte de l'appel), `_record` (issue d'un essai : finie, recul, abandon ; garde de génération `CONNECT_CLEANUP_FENCED`), `connect_connection_cleanup_hold` (jeton d'une connexion supprimée gardé tant que des reprises restent) ; session système |
| Compteurs | `connect_usage_flush` (totaux d'un nœud ajoutés par lots de 500 au plus, identifiant de lot : lot déjà ajouté rendu `replayed` ; session système), `connect_usage_list` (jours d'une période de 400 jours au plus, filtres, totaux ; droit `connect.audit.read`) |
| Journal, maintenance | `connect_audit_list`, `_verify` ; `connect_purge_due` (dont les compteurs plus anciens que la conservation) |
| Appui de l'hôte | `connect_definition_auth` (moyen d'authentification de la version en service : adresses d'autorisation, de jeton et de révocation, PKCE, séparateur des portées, authentification du client, champs du compte ; adresse de base et opération « qui suis-je » ; session système ou `connect.worker`), `connect_connection_remote_revoke_record` (issue d'une révocation chez le fournisseur au journal ; session système), `connect_health` (résumé de la sonde, des nombres seulement ; session système ou `connect.worker`) |

Toutes : `$params: object` unique, entrées contrôlées par le moteur de `lyxal_core`
(`fn::validation_object_execute`, ou `fn::validation_fields_execute` pour les fonctions appelées à
chaque appel ou réception), retour `fn::result_ok` / `fn::error_result`, `COMMENT`, écriture
principale vérifiée (`CONNECT_WRITE_FORBIDDEN`). Les identifiants passent en texte `table:clé`.
Les fonctions `fn::connect_op_*` des connecteurs et les fonctions déclarées
`fn::connect_declared_request` et `_response` ne sont pas publiques : seul `ConnectorRunner` les
appelle.

### Droits (`seeds/connect_auth.surql`)

`organization_admin` reçoit les permissions d'organisation (`connect.catalog.read`,
`.connection.read`, `.connection.create`, `.connection.use`, `.connection.manage`, `.app.manage`,
`.webhook.manage` (points d'arrivée, boîte d'arrivée et abonnements d'interrogation), `.audit.read`, `.settings.manage`) ; `organization_member` la lecture du
catalogue ; `platform_admin` `connect.installation.manage`. `connect.definition.publish` (publier
à chaud, avec l'assurance la plus haute et récente) et `connect.worker` (compte de service) ne
sont attribuées à aucun rôle. Le connecteur HTTP générique (`http`) ne se connecte qu'avec
`connect.connection.manage`.

Droits, appelant et rôles lus par les seuls contrats publics de `lyxal_auth`
(`fn::auth_has_permission`, `fn::auth_session_valid`, `fn::auth_context`,
`fn::auth_identity_permissions`, `fn::auth_assurance_check`, `fn::auth_organization_member_roles`
pour une connexion partagée avec des rôles) : aucune lecture de ses tables ni de `$auth`.

### Événements (`fn::event_publish` vérifié)

`connect.definition.published` (installation d'une version, par la release ou à chaud) ; `connect.app.created`, `.updated`, `.disabled` ;
`connect.connection.created`, `.activated`, `.updated`, `.reauth_required`, `.error`,
`.refresh_failed`, `.revoked`, `.deleted` ; `connect.webhook.created`, `.expired`, `.deleted`,
`.received` (charge : message, point d'arrivée, connexion, connecteur, déclencheur, type chez le
fournisseur, module abonné) ; `connect.trigger.items` (nouveautés d'une passe d'interrogation, en
un lot : abonnement, connexion, connecteur, déclencheur, module abonné, numéro du lot, nombre et
identifiants des messages de la boîte d'arrivée), `connect.trigger.cursor_reset` (curseur refusé
par le fournisseur, repris neuf : des changements peuvent manquer) et
`connect.webhook.remote_cleanup_failed` (suppression chez le fournisseur abandonnée après les
reprises : reprise, point d'arrivée, organisation, connexion, connecteur, déclencheur, essais, code
`CONNECT_CLEANUP_EXHAUSTED` et dernier code ; jamais l'identifiant chez le fournisseur). Abonnement, intervalle modifié et
désabonnement d'interrogation, issue de chaque suppression d'un abonnement chez le fournisseur
(reprises comprises) et abandon d'une reprise, réaffichage d'une
adresse, étapes d'une rotation et secret reçu à la poignée de main sont notés au journal
(`trigger.subscribe`, `trigger.update`, `trigger.unsubscribe`, `webhook.remote_delete`,
`webhook.remote_cleanup_abandon`, `webhook.url_reveal`,
`webhook.rotate_begin`, `webhook.rotate`, `webhook.rotate_abort`, `webhook.rotate_finish`,
`webhook.rotate_unsettled`, `webhook.rotate_settled`, `webhook.secret_learned`, `webhook.secret_learn_undo`). Charges : identifiants, connecteur, état et codes ; jamais de jeton, de corps, de
compte extérieur ni de libellé. Le corps d'un message reçu se lit par `fn::connect_inbox_get`, avec
les droits du consommateur.

## Connecteurs : paquets, catalogue, installation et publication

Un connecteur est un **paquet** `connectors/<id>/` : en-tête `connector.json`, opérations
déclarées en JSON par service (`services/<service>.json`), fonctions SurrealQL **pures**
`fn::connect_op_<id>_v<majeure>_*` pour les seuls cas particuliers (`functions/*.surql`). Le
format est décrit dans [`CONNECTORS.md`](CONNECTORS.md). Les paquets ne sont pas dans
`[resources]` du manifeste : `build.rs` les compresse (liasse JSON `{ chemin: texte }` compressée
par `miniz_oxide`) et le crate les embarque (`EmbeddedPackage`, `RELEASE_CONNECTORS`).

1. **Contrôle** (`ConnectorPackage::check`, seul endroit des règles du paquet) : disposition,
   tailles et limites (décision L40), JSON fermé, déclarations cohérentes, fonctions propres
   présentes et toutes utilisées, fichiers SurrealQL sur liste blanche (`ConnectorChecker`) ;
   empreinte SHA-256 du paquet (`lyxal_crypto`) ;
2. **Catalogue publié** (décision L36, plan §17.52) : le hook `install` de `ConnectModule`
   **annonce** les paquets embarqués avec l'empreinte SHA-256 de leur liasse
   (`fn::connect_catalog_announce`) ; sa durée ne dépend pas du nombre de connecteurs. La tâche
   `connect.catalog_install`, lancée dans la même transaction, enregistre ensuite un par un les
   paquets en attente (`PackageRegistry::register_pending`, `fn::connect_package_register` : une ligne
   `connect_package`, les opérations cherchables `connect_operation`), **sans rien installer**.
   Un paquet déjà enregistré avec la même liasse est sauté avant toute décompression ; un arrêt ne
   perd que le paquet en cours, repris au redémarrage ; un paquet refusé est noté (journal
   `package.refuse`, sonde « dégradé ») et n'arrête ni les autres ni l'hôte. Un paquet annoncé pas
   encore enregistré rend `CONNECT_CATALOG_REGISTERING` (reprise possible), jamais « introuvable ».
   Un paquet retiré de la release reste au catalogue ; un paquet plus récent publié à chaud est gardé ; même numéro et autre empreinte :
   refusé (`CONNECT_DEFINITION_CHECKSUM_MISMATCH`) ;
3. **Installation à l'activation** (`DefinitionInstaller::ensure_installed`, appelée par les routes
   de l'hôte avant la première connexion) : un paquet annoncé pas encore enregistré l'est d'abord,
   depuis le binaire, sans attendre la tâche ; rien si la version la plus récente est en service ;
   sinon `fn::connect_definition_publish_begin` (session système) rend l'action (`install`,
   `unchanged`, `keep_newer`), puis une seule transaction de la session système : `DEFINE
   FUNCTION OVERWRITE` des fonctions propres, `REMOVE FUNCTION` des fonctions de la version
   précédente absentes de la nouvelle, `fn::connect_operations_register` pour toutes les
   opérations (forme contrôlée par le moteur de `lyxal_core` une fois pour le paquet, colonne par
   colonne, `CONNECT_OPERATION_DECLARATION_INVALID` ; chaque définition distincte d'un champ
   d'entrée vérifiée une fois par le moteur du Core ; une instruction `INSERT`),
   puis `fn::connect_definition_register` (en-tête contrôlé contre le format, les profils des
   opérations et les schémas spéciaux du binaire, ancienne version `superseded`, journal,
   événement) ; un refus lève une erreur et annule tout, les fonctions précédentes restent en
   place ;
4. **Nouvelle release** : un paquet installé dont une version plus récente d'une autre empreinte
   est enregistrée est réinstallé par la tâche `connect.catalog_install`
   (`DefinitionInstaller::reinstall_stale`, `CatalogInstallHandler`), après l'enregistrement
   de la release et chaque nuit à 03:17 UTC ; l'ancienne version sert les opérations jusque-là ;
5. **Publication à chaud** (`DefinitionInstaller::publish`) : session de l'appelant, droit propre
   et `fn::auth_assurance_check({ min_aal: "highest_available", fresh: true })` ; version plus
   grande que celle en service pour la majeure (`CONNECT_DEFINITION_VERSION_NOT_NEWER`) ;
   installation (étape 3), puis enregistrement au catalogue : un paquet refusé n'y entre jamais ;
6. un refus est journalisé par `fn::connect_definition_publish_fail` (règle, fichier et ligne,
   jamais le contenu).

Publication par la route `POST /api/v1/connect/definitions` de `lyxal-server` (corps JSON
`{ files: { <chemin>: <texte> } }`, 16 Mio de fichiers au plus) : version, empreinte et action
rendues ; un paquet refusé rend `CONNECT_PACKAGE_INVALID` (règle du paquet) ou
`CONNECT_DEFINITION_FORBIDDEN_STATEMENT` (règle d'un fichier SurrealQL), avec la règle, le
fichier et la ligne (`ConnectError::Forbidden`).

**Mesure à l'échelle** (plan §5.1 et A1 bis ; `cargo test -p lyxal_connect --release --test it
scale -- --ignored --nocapture --test-threads 1`, avec `LYXAL_SURREAL_WS_URL=ws://…` pour un
serveur ; paquets synthétiques d'opérations déclarées, compilation optimisée, mesuré le
2026-12-01 sur une machine de 4 cœurs) :

| Étape | Moteur embarqué `mem://` | Serveur `surreal` 3.3.4 (`ws://`) |
| :--- | ---: | ---: |
| Contrôle Rust d'un paquet de 1 500 opérations (21 Kio compressés) | 57 ms | 77 ms |
| Enregistrement au catalogue de ce paquet (`fn::connect_package_register`) | 2,1 s | 1,4 s |
| Installation de ce paquet (une transaction ; un champ d'entrée commun) | 4,0 s | 2,0 s |
| Même taille, cinq champs d'entrée dont deux propres à chaque opération : installation | 7,2 s | 4,1 s |
| Enregistrement de 32 autres paquets de 1 500 opérations | 94 s (2,2 s puis 3,3 s) | 46 s (1,4 s à 1,6 s) |
| Table pleine (51 000 lignes) : enregistrement ; installation d'un paquet de 1 500 opérations | 3,0 s ; 4,8 s | 1,5 s ; 2,0 s |
| Recherche sur 51 000 opérations (`fn::connect_operation_search`, 50 résultats) : mots rares ; mot présent partout ; aucun résultat | 16 à 40 ms ; 45 à 54 ms ; 8 ms | 11 à 13 ms ; 18 à 28 ms ; 5 ms |
| Paquet de 3 000 opérations et 13 Mio d'opérations (limite de 16 Mio) : enregistrement ; installation | — | 4,6 s ; 25 s |

Le paquet de près de 16 Mio passe en une requête WebSocket
(limite par défaut du SDK : 64 Mio par message). Son installation reste longue (25 s sur le
serveur, 33 s embarqué) : la base recopie une valeur à chaque lecture, et 13 Mio de schémas
d'entrée y sont lus, contrôlés et écrits ; elle tient dans les 60 s du jeton de publication (5 minutes pour un paquet de la release).

**Opérations déclarées** (décision L33, `functions/connect_declared.surql`) :
`fn::connect_declared_request($op, $p)` et `fn::connect_declared_response($op, $p)`, pures,
exécutées par `ConnectorRunner` sous l'accès sans droits, lisent la déclaration de l'opération
(`$op`, remise par `fn::connect_operation_prepare`) : liaisons `input.`, `config.`, `account.`,
`page.` ; corps JSON, formulaire, GraphQL ou encodeur ; en-têtes JSON (`json_headers`) ; dix styles de
pagination (dont l'adresse complète de la page suivante, contrôlée en Rust comme l'adresse de
base, et la suite par une autre opération) ; sept styles d'erreur vers la liste fermée des codes ;
sortie par pointeur JSON.

## Exécution d'une opération (PR 3)

`ConnectClient::execute(&appelant, ExecuteRequest { tenant, connection, operation:
"slack@0/chat_post_message", input, actor, idempotency_key, max_pages, page, language,
cancellation })` → `ExecuteOutput { operation, status, output, pages, next, definition: { id,
version, request_fingerprint, response_fingerprint }, timings }` ou `ExecuteError { error,
details, outcome_unknown, definition, remote }`. Schéma « préparer, appeler hors
transaction, lire » (décision L27) :

1. **Préparation** (`fn::connect_operation_prepare`) dans la session de l'appelant, ou dans la
   session système au nom de l'acteur désigné : droits et visibilité, connexion active,
   connecteur permis, portées accordées (`CONNECT_SCOPE_MISSING` avec `missing` : autorisation
   progressive), entrées validées par `lyxal_core` (`CONNECT_INPUT_INVALID` avec le détail par
   champ, rendu dans `ExecuteError::details`), clé d'idempotence contrôlée par
   `fn::validation_idempotency_key`, adresse de base et hôtes permis ;
2. **Profil** (`Catalog`) : débit déclaré et moyen d'authentification connu du binaire, gardés en
   mémoire par `<connecteur>@<majeure>` et empreinte (une publication change l'empreinte : le
   profil est relu, sans événement à écouter) ;
3. **Identifiants** : jeton OAuth de `TokenSource` (servi sans lire le coffre-fort tant qu'il est
   gardé et loin de son échéance), jeton `client_credentials` demandé au point de jeton déclaré et
   gardé en mémoire seulement (secret client de l'application lu dans `lyxal_secrets`), ou valeur
   saisie lue dans `lyxal_secrets` ; jamais visibles des fonctions du connecteur ;
4. **Fonction de requête** (déclarée ou propre ; `ConnectorRunner`, accès sans droits) →
   description contrôlée →
   adresse = adresse de base + segments encodés + paramètres ; destination **déclarée** (hôtes
   des données : noms exacts, suffixes « le nom et ses sous-noms ») ou **choisie** (connecteur
   HTTP générique : seul hôte de `config.base_url`, contrôle SSRF complet de `lyxal_outbound`) ;
   secret appliqué au dernier moment (`bearer`, `basic`, `api_key_header` avec l'en-tête déclaré
   `header`, `api_key_query` avec le paramètre déclaré `param`, `body_key` avec les
   champs déclarés du corps) ; corps JSON (le type de contenu
   posé par la fonction est gardé), formulaire, texte, octets, ou encodeur nommé ;
5. **Transport** (`lyxal_outbound`) : débit (seau par connexion, application ou connecteur, débit
   déclaré divisé par le nombre de nœuds vivants qui hébergent `lyxal_connect`, relu chaque
   minute par `fn::runtime_node_list`), reprises génériques (lecture et écriture idempotente sur
   `429`, `5xx`, panne ; écriture seulement sur `429`), `Retry-After`, annulation ; en-tête
   d'idempotence déclaré (`idempotency_header`) avec la clé de l'appelant ou une clé tirée par
   `OsRng`, la même à chaque essai ;
6. **Fonction de réponse** (déclarée ou propre) : `{ output, next }` (corps binaire remis en
   `{ size, content_type, content_base64 }`) ou un code de la liste fermée. Dans le même budget
   d'essais (3 par défaut) : `CONNECT_REMOTE_RATE_LIMITED` et `CONNECT_REMOTE_UNAVAILABLE` sont
   repris pour une lecture ou une écriture idempotente (attente `retry_after` des détails, 60 s au
   plus, sinon recul) ; `CONNECT_REMOTE_AUTH_FAILED` d'une connexion OAuth provoque au plus un
   renouvellement du jeton (réservé à génération) puis un nouvel envoi ;
7. **Pagination** : `next` remis tel quel comme `page`, jusqu'au plafond demandé (`max_pages`, 1
   par défaut) et à celui de l'opération (100 au plus) ; une pagination `continue_operation`
   appelle l'opération de suite avec la page pour entrées ; la page suivante non lue est rendue
   (`next`) pour reprendre plus tard (`ExecuteRequest::page`) ;
8. **Dernier usage** (`fn::connect_usage_touch`) noté au plus une fois par minute et par nœud
   (mémoire du nœud : pas d'aller-retour pour les autres appels).

Échecs de transport traduits (aucun masqué, §11.4) : destination refusée
`CONNECT_DESTINATION_FORBIDDEN` (rien n'est parti), requête impossible `CONNECT_REQUEST_INVALID`,
identifiants inutilisables `CONNECT_SECRET_UNAVAILABLE`, réponse trop grande
`CONNECT_RESPONSE_TOO_LARGE`, arrêt demandé `CONNECT_CANCELLED`, écriture partie sans réponse
`CONNECT_OUTCOME_UNKNOWN` (jamais rejouée), sinon `CONNECT_REMOTE_UNAVAILABLE`. Une écriture qui
reçoit un `5xx` porte `outcome_unknown` quel que soit le code rendu par le connecteur.
`ExecuteError::remote` distingue un refus de la préparation (droits, état : `false`) d'un échec
chez le service ou dans le connecteur (`true`).

**Essai d'une connexion** (`ConnectClient::test`) : opération d'essai des données (`test`), puis
« qui suis-je » (`whoami`) si elle est déclarée et différente ; résultat noté
(`fn::connect_connection_test_record`) ; une connexion par clé en attente ou en erreur est activée
si l'essai réussit (`fn::connect_connection_activate`, compte extérieur `{ account_id,
account_label }` rendu par « qui suis-je ») ; un compte déjà relié, à la même adresse, à une autre connexion de
l'organisation fait échouer l'essai (`CONNECT_CONNECTION_EXISTS`). La préparation d'un essai
(`test: true`) ne permet que ces deux opérations, accepte une connexion `pending` ou `error`, et
laisse aussi faire son propriétaire titulaire de `connect.connection.create`.

**« Qui suis-je » d'une autorisation OAuth** (`OAuthFlow::with_client`) : quand la réponse du point
de jeton ne porte pas le compte extérieur (Google, Microsoft : `token_fields` absent),
l'opération « qui suis-je » est appelée avec le jeton obtenu, avant d'écrire quoi que ce soit ;
en échec, l'autorisation échoue (`CONNECT_OAUTH_EXCHANGE_FAILED`).

**Encodeurs de corps** (`src/encoder.rs`, liste fermée) : `mime_base64url` (message RFC 5322
fabriqué par `lettre`, rendu `{ raw, threadId }` pour Gmail), `multipart_related` (téléversement
Google Drive : métadonnées JSON sérialisées par Rust, contenu décodé du Base64) et
`multipart_form_data` (formulaire en plusieurs parties : champs texte et un fichier) ; séparations
tirées par `OsRng` ; `form_brackets` (formulaire `application/x-www-form-urlencoded` à crochets de
Stripe : objets en `clé[sous-clé]`, listes en `clé[0]`, valeurs vides omises ; 8 niveaux et
4 096 champs au plus, noms sans crochet ni caractère de contrôle, PR V1-1). **En-têtes JSON** (`json_headers`) : objet sérialisé par Rust en JSON ASCII
(caractères hors ASCII en `\uXXXX`, décision L45), contrôlé comme un en-tête.

### Mesure des allers-retours

`cargo test -p lyxal_connect --test it measure -- --ignored --nocapture` (avec
`LYXAL_SURREAL_WS_URL=ws://…` pour un serveur) : 300 appels de `test_echo@0/ping` par une connexion
Bearer, faux fournisseur local. Mesuré le 2026-11-30, **compilation de développement** (sans
optimisation) de `lyxal_connect` et du moteur embarqué ; serveur : binaire `surreal` 3.3.4 en
mémoire sur la boucle locale (`ws://127.0.0.1`), pas un serveur distant sur le réseau.

| Étape (médiane / 99ᵉ centile, ms) | `mem://` embarqué | serveur `ws://` local |
| :--- | ---: | ---: |
| Préparation (`fn::connect_operation_prepare`) | 28,9 / 42,5 | 19,1 / 31,6 |
| Identifiants (lecture d'une valeur saisie dans `lyxal_secrets`) | 49,5 / 71,9 | 32,8 / 46,3 |
| Fonction de requête du connecteur | 1,9 / 2,7 | 1,7 / 2,5 |
| Fonction de réponse du connecteur | 2,8 / 3,9 | 2,7 / 4,2 |
| Base, total | 83,2 / 116,4 | 56,8 / 76,2 |

Cinq allers-retours au plus par appel (préparation, identifiants, deux fonctions du connecteur,
dernier usage une fois par minute) ; quatre pour une connexion OAuth au jeton gardé (aucune
lecture du coffre-fort). Les deux fonctions du connecteur (coût propre du modèle hybride) coûtent
moins de 5 ms à elles deux, soit environ 6 % (embarqué) à 8 % (serveur) du temps passé en base ;
l'essentiel est la préparation (moteur de validation de `lyxal_core`) et la lecture d'une valeur
saisie dans `lyxal_secrets` (ticket de lecture tracé et entrée de journal par lecture). Le temps
HTTP mesuré (≈ 115 à 140 ms) est dominé par le seau de débit du connecteur d'essai (5 requêtes par
seconde) : l'appel entier dure 200 ms par construction. Aucun remède n'est appliqué :
points soumis au CTO dans [`ROADMAP.md`](ROADMAP.md).

## Webhooks entrants (PR 4)

Plan §9.1 (décision L14). Déclarer un webhook dans un connecteur : [`CONNECTORS.md`](CONNECTORS.md)
§13.

**Points d'arrivée** (`Webhooks`, route `POST /api/v1/connect/endpoints` de l'hôte, au nom de
l'appelant, droit `connect.webhook.manage`) : rattachés à une connexion (abonnement, point
manuel), à une application OAuth (webhook d'application : une adresse pour toute l'application,
Slack), ou à la seule organisation pour un connecteur de réception seule (`destination: "none"`,
webhook générique `webhook`). Clé de l'adresse tirée par `OsRng` (256 bits, base64url) ; seule son
empreinte SHA-256 est en base (`key_hash`, illisible). Secret de signature selon le déclencheur
(`secret`) : tiré par Lyxal, saisi (application Slack, point Stripe créé à la main), ou rendu une
seule fois par le fournisseur (point Stripe créé par l'API) ; rangé dans `lyxal_secrets` au chemin
`connect/webhooks/<clé du point>/signing_secret` (`{ secret, key }` : la clé de l'adresse y est
gardée pour la redonner au fournisseur quand un abonnement est recréé ; sorte `signing_key`,
`lyxal_connect` seul consommateur, `restricted`). L'adresse
(`<public_base_url>/api/v1/connect/webhooks/<clé>`), et le secret tiré par Lyxal d'un point
manuel, sont rendus **une seule fois**. Tout échec (secret, abonnement) retire le point et détruit
son secret.

**Abonnements chez le fournisseur** (`subscriptions`, schémas spéciaux écrits en Rust parce
qu'ils portent ou reçoivent le secret, qui ne passe donc jamais par une fonction SurrealQL) :
`google_watch` (canal `watch` ; un canal ne se prolonge pas, il est recréé puis l'ancien arrêté),
`ms_graph_subscription` (création avec `clientState`, adresse des notifications et du cycle de vie,
prolongation par `PATCH`, recréation après un `404` ou `subscriptionRemoved`),
`stripe_webhook_endpoint` (point créé par l'API, secret `whsec_…` lu par Rust dans la réponse et
rangé aussitôt ; jamais renouvelé). Contexte de chaque appel : `fn::connect_webhook_call_prepare`
(session système, **au nom de l'auteur du point**, qui doit pouvoir encore utiliser la
connexion) ; transport : `ConnectClient::call_scheme` (destination déclarée, secret de la
connexion appliqué au dernier moment, jeton renouvelé une fois sur `401`, `lyxal_outbound`).
Renouvellement : tâche `connect.webhook_renew` (toutes les heures), abonnements échéant dans les
24 heures ou dont le fournisseur a demandé le renouvellement ; échus : `expired` (événement
`connect.webhook.expired`).

**Réception** (`WebhookReceiver`, route `POST /api/v1/connect/webhooks/<clé>`, sans session) :

1. débit par adresse IP de l'expéditeur (600 par minute et par nœud par défaut) puis par point
   d'arrivée (1 200), `429` au-delà (section `[connect]` de l'hôte) ;
2. `fn::connect_webhook_resolve` par l'empreinte de la clé : clé inconnue, mal formée, point
   retiré, expiré ou connexion révoquée → `404` identique, sans corps, après une seule requête à
   la base dans tous les cas ;
3. taille annoncée (`Content-Length`) au-delà de `webhook_max_bytes` (256 Kio par défaut, 1 Mio
   au plus) → `413` avant toute lecture ; le corps est ensuite lu borné à cette taille ;
4. `GET` : poignée de main déclarée servie en `GET` seulement (Meta, Dropbox, X ; voir
   « Points d'arrivée (PR A4) »), sinon `404` identique ; `POST` : poignée de main
   `validationToken` de Microsoft renvoyée en texte (avant la vérification : Microsoft ne signe pas
   ce message ; 1 024 caractères au plus) ; secret attendu de la poignée de main (Asana, Notion) ;
5. secrets lus dans `lyxal_secrets` (cache de 60 s par nœud, oublié au retrait, à la rotation et
   au secret reçu par ce nœud) : secret en service, nouveau secret d'une rotation en attente,
   ancien secret pendant le chevauchement, un seul suffit ; vérification par le schéma nommé
   (`hmac` paramétré, `ed25519`, `rsa_sha256`, `shared_token`, par `lyxal_crypto`, comparaisons
   en temps constant ; horodatage signé à 5 minutes près par défaut) ; échec → `401` sans corps,
   compté pour la sonde, journalisé avec le seul code et le réseau masqué de l'expéditeur ;
6. défi `url_verification` de Slack renvoyé en texte et défi `endpoint.url_validation` de Zoom
   (après la vérification) ; message `sync` de Google accepté sans être rangé ;
7. corps : objet JSON (vide : `{}` ; sinon `400`), tableau JSON si `items` vaut `""` (lot F5), formulaire encodé (`body_format: "form"`,
   Twilio : rangé en objet de textes), ou lot d'éléments au pointeur `items`
   (Microsoft) ; pour chaque élément : identifiant (pointeur, en-têtes déclarés, sinon empreinte
   SHA-256), type, compte routé d'un webhook d'application, en-têtes gardés ; notifications de cycle
   de vie de Microsoft passées à `fn::connect_webhook_lifecycle` (`missed` est rangé, type
   `lifecycle.missed`) ; `fn::connect_inbox_record` (doublon : rien de plus) ;
8. `200`. Aucun traitement métier pendant la requête : l'abonné réagit à
   `connect.webhook.received` et lit le corps par `fn::connect_inbox_get`.

**Retrait** (`DELETE /api/v1/connect/endpoints/{id}`) : l'adresse répond `404` aussitôt,
l'abonnement est supprimé au mieux chez le fournisseur (au nom de l'auteur), puis le secret de
signature est **détruit aussitôt** (`fn::connect_webhook_secret_destroy`, décision du CTO) ; un
refus du coffre-fort est rendu et la tâche `connect.purge` reprend. Une connexion supprimée
retire ses points d'arrivée et détruit leurs secrets avec le sien.

## Points d'arrivée : adresse, rotation, vérifications, poignées de main (PR A4)

Plan §4.10 et §5.4 (décision L43). Déclarer une vérification ou une poignée de main :
[`CONNECTORS.md`](CONNECTORS.md) §14.

**Adresse réaffichée** (`Webhooks::reveal_url`, route `GET /api/v1/connect/endpoints/{id}/url`,
au nom de l'appelant, droit `connect.webhook.manage`) : `fn::connect_webhook_url_reveal` contrôle
le droit et l'état (point actif), compte et date le réaffichage (`url_reveals`,
`url_revealed_at`) et le journalise (`webhook.url_reveal`, sans valeur) ; l'hôte lit la clé de
l'adresse dans la fiche du secret en service (`{ secret, key, verify_token }` de `lyxal_secrets`,
lecture tracée par le coffre-fort ; illisible : `CONNECT_WEBHOOK_URL_UNAVAILABLE`). La réponse
porte aussi le jeton de vérification d'une poignée de main `GET` de Meta (`verify_token`) et le
jeton reçu de Notion (`verification_token`), à recopier chez le fournisseur.

**Rotation sans coupure** (`Webhooks::rotate`, route `POST /api/v1/connect/endpoints/{id}/rotate`,
corps `{ overlap_seconds, signing_secret }`, au nom de l'appelant, même droit) :

1. `fn::connect_webhook_rotate_begin` : point actif, aucune rotation en attente ni chevauchement en
   cours (`CONNECT_WEBHOOK_ROTATION_IN_PROGRESS`), chevauchement de 1 h à 7 jours (24 h par
   défaut), secret reçu à la poignée de main jamais changé par Lyxal
   (`CONNECT_WEBHOOK_STATE_INVALID`) ; chemin du nouveau secret réservé
   (`…/signing_secret_r<rang>`), rotation en attente journalisée (`webhook.rotate_begin`) ;
2. nouveau secret selon l'origine du déclencheur : tiré par `OsRng` (`generated`), saisi
   (`supplied`, clé publique d'une signature asymétrique contrôlée), ou rendu par le fournisseur
   (`provider` avec abonnement : nouvel abonnement créé d'abord) ; rangé dans une nouvelle fiche
   (`signing_key`, `lyxal_connect` seul consommateur, `restricted`) avec la clé de l'adresse et
   le jeton de vérification : la réception l'accepte **dès son rangement** ;
3. abonnement chez le fournisseur (`subscriptions::rotate`) : canal Google et abonnement Microsoft
   recréés avec le nouveau jeton ou `clientState`, point Stripe et abonnements Qonto et Pennylane
   recréés (nouveau secret rendu), crochet GitHub et webhook Brevo modifiés en place, Shopify
   inchangé (secret de l'application) ;
4. `fn::connect_webhook_rotate_commit` (session système) : le nouveau secret passe en service,
   l'ancien reste accepté jusqu'à `previous_valid_until` (journal : `webhook.rotate`) ; un
   abonnement recréé (canal Google, abonnement Microsoft, point Stripe, Qonto, Pennylane) **garde
   l'ancien** chez le fournisseur pendant le chevauchement (décision du CTO du 2026-12-02 :
   `previous_subscription` — identifiant, ressource, échéance —, écrit par la seule session
   système) : ses renvois (nouvelles tentatives de Stripe, notifications de l'ancien canal),
   signés avec l'ancien secret, sont reçus ; il n'est jamais renouvelé
   (`connect.webhook_renew` ne voit que l'abonnement en service ; échu avant la fin du
   chevauchement, il est simplement oublié), et ses notifications de cycle de vie Microsoft
   (`subscriptionId` de l'ancien abonnement) sont acquittées sans rien demander ;
5. fin du chevauchement : la tâche `connect.purge` (handler `PurgeHandler`) supprime d'abord
   l'ancien abonnement au mieux chez le fournisseur (`Webhooks::remove_previous_subscriptions` :
   `fn::connect_webhook_previous_due`, suppression au nom de l'auteur, issue notée par
   `fn::connect_webhook_previous_removed` et journalisée `webhook.remote_delete` avec
   `previous: true`, sans adresse ni secret, comptée par la sonde ; échec repris à la purge
   suivante, abandonné et compté (`previous_subscriptions_abandoned`) au troisième ; échu : rien
   à supprimer), **puis** `fn::connect_purge_due` détruit l'ancien secret aussitôt
   (`fn::connect_webhook_rotation_cleanup` → `fn::secrets_consumer_secret_destroy`, journal
   `webhook.rotate_finish`), seulement une fois l'ancien abonnement supprimé ou abandonné ; la
   réception refuse l'ancien secret dès `previous_valid_until` passé. Retrait du point ou
   suppression de la connexion pendant le chevauchement : l'ancien abonnement est supprimé au
   mieux avec le nouveau (à la suppression d'une connexion, sans nouvel essai : le jeton va être
   révoqué). Bascule à issue inconnue : rien n'est supprimé tant que l'issue n'est pas levée.

Tout échec après la demande abandonne la rotation (`fn::connect_webhook_rotate_abort` : nouveau
secret détruit, abonnement neuf supprimé au mieux, `webhook.rotate_abort`) ; le secret en service
est inchangé. Une rotation restée en attente plus de 15 minutes (arrêt du nœud) est abandonnée
par la purge.

**Issue inconnue d'une écriture en place** (crochet GitHub, webhook Brevo : le nouveau secret est
écrit dans l'abonnement existant, et le fournisseur peut l'appliquer sans que la réponse arrive —
délai dépassé, échange interrompu, `5xx`) : un nouveau secret peut-être en service chez le
fournisseur n'est **jamais détruit** tant que l'issue n'est pas connue.

1. l'envoi est marqué avant d'être fait (`fn::connect_webhook_rotate_remote_mark`,
   `rotation.remote_at`) ; dès lors l'abandon exige `provider_unchanged` (le fournisseur garde à
   coup sûr l'ancien secret), sinon `CONNECT_WEBHOOK_STATE_INVALID` ;
2. issue inconnue : la même écriture (idempotente) est réémise une fois ; confirmée, la rotation
   se poursuit ;
3. sinon l'ancien secret est rendu au fournisseur ; confirmé, la rotation est abandonnée
   (`CONNECT_WEBHOOK_SUBSCRIPTION_FAILED`) ; refus franc du fournisseur dès le premier envoi :
   abandon aussi (rien d'appliqué) ;
4. rien de confirmé : la rotation **bascule à issue inconnue** (`fn::connect_webhook_rotate_commit`
   avec `settled: false`) — nouveau secret en service, ancien accepté **sans échéance** et jamais
   détruit par la purge, `rotation_unsettled_at` noté, compté (`rotations_unsettled`) et journalisé
   (`webhook.rotate_unsettled`, sans secret ni adresse) ; la rotation rendue le montre
   (`webhook.rotation_unsettled_at`) ; nouvelle rotation refusée
   (`CONNECT_WEBHOOK_ROTATION_IN_PROGRESS`) ;
5. la tâche `connect.webhook_renew` (toutes les heures) réécrit le secret en service chez le
   fournisseur (`Webhooks::settle`) ; confirmé, `fn::connect_webhook_rotate_settled` lève l'issue
   (`webhook.rotate_settled`) et l'ancien secret reste accepté jusqu'à la fin du chevauchement,
   une heure au moins, puis la purge le détruit ;
6. bascule refusée par sa fonction après une écriture confirmée : l'ancien secret est rendu,
   abandon seulement si ce rendu est confirmé ; base injoignable pendant la bascule (elle a pu
   être écrite) : rien n'est rendu, la rotation reste en attente ; arrêt du nœud après l'envoi : la rotation reste en attente, et la
   purge (15 minutes) la **bascule à issue inconnue** au lieu de l'abandonner (aucun secret
   détruit), puis l'étape 5 la confirme. Le
nouveau secret tiré par Lyxal d'un point manuel est rendu **une seule fois**. Le retrait d'un point
détruit ensemble le secret en service, l'ancien et le nouveau.

**Vérifications** (`webhook::verify`, liste fermée `hmac`, `ed25519`, `rsa_sha256`,
`shared_token` ; les anciens `slack_v0`, `stripe_v1`, `hmac_sha256_hex` sont devenus des cas du
schéma `hmac`) :

* `hmac` : algorithme `sha256` ou `sha1` (vérification seulement, `verify_external_hmac_sha1`),
  encodage `hex` ou `base64`, contenu signé (`body`, `timestamp.body`, `timestamp+body`,
  `v0:timestamp:body`, `url+body`, `body+url`, `method+url+body+timestamp`, `url+sorted_params`),
  en-tête et préfixe, ou liste `t=…,v1=…` (Stripe : une des signatures suffit), horodatage (en-tête
  ou liste, secondes ou millisecondes, tolérance de 30 s à 1 h, 5 minutes par défaut) ; l'adresse
  signée est l'adresse publique remise par l'hôte (`public_base_url`, chemin et paramètres reçus) ;
* `ed25519` (Discord) et `rsa_sha256` (Wise) : clé publique saisie (Ed25519 en hexadécimal ou
  Base64 ; RSA en PEM ou DER Base64), contrôlée à la création et à la rotation
  (`CONNECT_INVALID_PARAMETERS`), signature vérifiée par `Ed25519PublicKey::verify` ou
  `RsaPublicKey::verify_rs256` ; `ecdsa_p256` (SendGrid) attend la vérification ES256 de
  `lyxal_crypto` (plan §10.4) ;
* `shared_token` : en-tête (préfixe permis, `Bearer`) ou pointeur dans chaque élément.

**Poignées de main** : `GET` (la réception n'accepte `GET` que pour elles) — `meta_hub_challenge`
(`hub.challenge` renvoyé si `hub.verify_token` est le jeton de vérification tiré par Lyxal à la
création, sinon `403`), `dropbox_challenge` (`challenge` renvoyé en texte,
`X-Content-Type-Options: nosniff`), `twitter_crc` (`{ response_token: "sha256=<Base64 du
HMAC-SHA256 du crc_token>" }`) ; `POST` — `zoom_url_validation` (après la vérification :
`{ plainToken, encryptedToken }`), `asana_hook_secret` et `notion_verification_token` (origine du
secret `handshake` : le secret de signature est envoyé par le fournisseur à sa poignée de main,
**reçu une seule fois** — `fn::connect_webhook_secret_learn` en trois temps : `reserve`
(réservation à jeton, échéance de 5 minutes, `secret_learning` ; une réservation vivante refuse
les autres envois, `403`), l'hôte range le secret dans la fiche du point en 30 s au plus, puis
`confirm` (au jeton de la réservation : `secret_learned_at` posé **après** le rangement réussi) ;
échec avant tout envoi au coffre-fort : `release` ; écriture du coffre-fort en échec ou trop
longue : la réservation n'est pas levée (l'écriture a pu passer) et échoit. Un nœud arrêté entre
la réservation et la confirmation ne bloque donc rien : la poignée de main suivante, rejouée par le
fournisseur, reprend la réservation échue. Une fois confirmé, plus aucun secret n'est appris (un
second envoi est refusé) ; tout autre message est refusé tant qu'il n'est pas reçu ;
`X-Hook-Secret` renvoyé à Asana). Défis bornés (1 024 caractères, sans caractère
de contrôle).

**Abonnements du lot B** (`subscriptions`, forme écrite d'après la documentation publique des
fournisseurs, confirmée sur la spécification à la PR B du connecteur : `github_hook` en B1,
`brevo_webhook` en B2, les autres à la PR B3) : `github_hook` (crochet d'un dépôt, `config.secret`),
`shopify_webhook_subscription` (mutations GraphQL `webhookSubscriptionCreate` et `…Delete`,
`userErrors` refusés), `brevo_webhook` (jeton porteur dans `auth`, vérifié en `shared_token` sur
`Authorization`), `qonto_webhook_subscription` et `pennylane_webhook_subscription` (secret rendu
par le fournisseur) ; aucun n'a d'échéance (rien à renouveler).

## Déclencheurs par interrogation (PR 5)

Plan §9.2 (décision L21). Déclarer un déclencheur par interrogation dans un connecteur :
[`CONNECTORS.md`](CONNECTORS.md) §14.

**Abonnement** (`Triggers`, routes `POST`, `GET` et `DELETE /api/v1/connect/triggers` de l'hôte,
au nom de l'appelant) : `fn::connect_trigger_subscribe` lie une connexion active à un déclencheur
`polling` de son connecteur, avec sa configuration (validée par le schéma `config` du déclencheur),
un intervalle (60 s à 24 h ; défaut : celui du déclencheur) et un abonné `{ module, ref }`. Droit
`connect.webhook.manage` (même droit que les points d'arrivée et la boîte d'arrivée), et
l'appelant, une personne, doit pouvoir utiliser la connexion : chaque passe appelle l'opération de
liste **en son nom** (droits contrôlés à chaque passe). Portées du déclencheur et de son opération
exigées (`CONNECT_SCOPE_MISSING`) ; un seul abonnement par connexion, déclencheur et configuration
(`CONNECT_TRIGGER_EXISTS`). La première passe est due aussitôt et lancée tout de suite
(`fn::scheduler_run_enqueue`, tâche `connect.poll` avec l'abonnement en argument, unique par
abonnement) ; sans exécutant sur le nœud, elle attend la passe planifiée.

**Passe** (`PollHandler`, tâche `connect.poll`, planifiée chaque minute, sans chevauchement) :

1. `fn::connect_poll_claim` (session système) réserve **un abonnement dû à la fois, juste avant sa
   passe** (50 au plus par exécution), le plus en retard d'abord, sous bail de 5 minutes à
   génération croissante : aucune réservation n'échoit en attendant la fin des passes précédentes ;
   les réservations suivantes d'une exécution écartent les abonnements déjà réservés depuis son
   début (`since` = instant `at` de la première réservation) ; un abonnement dont la connexion
   n'est pas active (à réautoriser, en erreur, révoquée) attend sans être réservé ni compté en
   échec ;
2. l'opération de liste est appelée par `ConnectClient::execute` (session système, au nom de
   l'auteur), **une page à la fois** : entrées = configuration + `cursor` (absent au premier
   passage), page suivante remise telle quelle ; budget d'essais, reprises, débit, renouvellement du
   jeton de toute exécution ;
3. chaque page est remise à `fn::connect_poll_commit` avec la génération (garde : réservation
   reprise par un autre nœud ou échue → `CONNECT_POLL_FENCED`, rien n'est écrit) : éléments
   contrôlés par le moteur de `lyxal_core` (clé, horodatage ISO 8601, type, données de 64 Kio au
   plus, 500 par page) ; **déduplication déclarée** : première occurrence d'une clé dans la page,
   clé jamais vue par l'abonnement (`connect_poll_seen`, sans limite de nombre), et, en mode `timestamp`, horodatage au
   moins égal au **repère fixé au début de la passe** (`high_water` : plus grand horodatage des
   passes terminées) ; le plus grand horodatage des pages de la passe est gardé à part
   (`pass_high_water`, même quand la passe reprend à une autre exécution) et promu dans
   `high_water` à la fin de la passe complète seulement (une réponse paginée des plus récents aux
   plus anciens ne fait donc pas écarter les éléments des pages suivantes) ; éléments déjà rangés écartés (index unique de la boîte
   d'arrivée) ; **premier passage** (`primed_at` absent) : rien n'est signalé, les clés sont notées
   (décision L21) ; quand il donne un curseur, l'opération est relue aussitôt depuis ce curseur,
   toujours sans rien signaler : un service au curseur inclusif, ou relu un jour en arrière, rend
   alors l'existant de la borne, qui n'est plus pris pour une nouveauté à la passe suivante ; ensuite, nouveautés rangées dans la boîte d'arrivée (source :
   l'abonnement) et signalées en un lot par `connect.trigger.items` (identifiants seulement) ;
   réservation prolongée de page en page ;
4. le curseur rendu n'est gardé qu'à la **fin de la passe** (dernière page, sans `next`) ; au-delà
   de 10 pages, la page suivante est gardée, la réservation libérée et la passe reprise à
   l'exécution suivante avec le même curseur ;
5. curseur refusé (`CONNECT_POLL_CURSOR_INVALID`, code de la liste fermée des fonctions de
   réponse) : remis à zéro (`reset`, événement `connect.trigger.cursor_reset`), premier passage
   refait aussitôt sans rien signaler ; tout autre échec (refus du fournisseur, réponse hors
   contrat `CONNECT_RESPONSE_INVALID`, droits perdus par l'auteur, déclencheur retiré de la
   version en service `CONNECT_TRIGGER_NOT_FOUND`) est compté (`failures`, `last_error_code`) et la
   passe suivante repoussée : intervalle doublé à chaque échec de suite, 6 heures au plus ; une
   passe réussie remet le compte à zéro. Arrêt du nœud pendant une passe : rien n'est compté, la
   réservation échoit et la passe est reprise.

Le consommateur réagit à `connect.trigger.items`, lit chaque élément par `fn::connect_inbox_get`
(avec ses droits) et note son traitement par `fn::connect_inbox_ack`. Désabonnement : l'abonnement
est supprimé (une passe en cours ne peut plus rien écrire) ; les éléments déjà rangés restent
jusqu'à leur purge.

**Intervalle modifié** (PR A5, `Triggers::update`, route `PATCH /api/v1/connect/triggers/{id}`,
corps `{ interval_seconds }`, au nom de l'appelant, droit `connect.webhook.manage`) :
`fn::connect_trigger_update` change l'intervalle (60 s à 24 h) et recalcule la prochaine passe
depuis la dernière passe réussie (tout de suite si elle est déjà due) ; avant le premier passage,
pendant une passe inachevée ou après des échecs (recul en cours), la prochaine passe est inchangée.
L'auteur de l'abonnement reste celui de la création. Journal : `trigger.update` (ancien et nouvel
intervalle). La garde de `connect_poll_state` n'admet de l'appelant que ce changement (intervalle
et prochaine passe ainsi recalculée).

**Connecteurs** : `google` → `gmail_messages` (historique Gmail : premier passage par
`users.getProfile`, puis `users.history.list` depuis l'`historyId`, messages ajoutés au libellé
suivi, `INBOX` par défaut ; historique trop ancien `404` → curseur repris) et `calendar_changes`
(agenda : synchronisation complète puis `events.list` par `syncToken`, chaque version d'un
événement signalée une fois, suppressions comprises, clé `calendar:` + empreinte SHA-256 de
l'identifiant et de la date de modification (`fn::utils_cache_key`, 73 caractères quelle que soit
la longueur de l'identifiant, jusqu'à 1 024 chez Google) ; jeton périmé `410` → curseur repris) ;
`google` → `drive_changes` (PR A5 : premier passage par `changes.getStartPageToken`, puis
`changes.list` depuis le jeton, pages par `nextPageToken`, curseur = `newStartPageToken` de la
dernière page, retraits et mises à la corbeille compris, clé `drive:` + empreinte du fichier et de
l'instant du changement ; jeton refusé `404`, ou `400` sur `pageToken` → curseur repris) ;
`microsoft` → `mail_changes` (courriels d'un dossier, `inbox` par défaut), `calendar_changes`
(agenda, dans une fenêtre de dates : voir ci-dessous) et `drive_changes` (OneDrive de la personne, ou lecteur désigné `drive_id`) par **requête
delta** (PR A5 : premier passage = synchronisation complète silencieuse, OneDrive par
`token=latest` sans rien énumérer ; pages par `@odata.nextLink` remis comme adresse complète
`{ url }` ; curseur = `@odata.deltaLink`, adresse complète appelée telle quelle à la passe suivante,
hôte contrôlé par Rust ; chaque version d'un élément signalée une fois, retraits compris, clé
`mail:`, `calendar:` ou `drive:` + empreinte de l'identifiant et de la version — `changeKey`,
`eTag` ; résumé sans corps ni participants ; `Prefer: odata.maxpagesize` pour le courrier et
l'agenda ; jeton d'état périmé `410` → curseur repris) ; `stripe` → `events_polled` (PR A5, en
complément du webhook `events` : liste des événements filtrable par types ; premier passage = une
page des plus récents, curseur = leur plus grand `created` (« 0 » s'il n'y en a aucun) ; passe
suivante `created[gte]` = curseur, des plus récents aux plus anciens par `starting_after`, plus
grand `created` porté de page en page (`top`) et gardé à la fin ; clé = identifiant de
l'événement, un événement de la même seconde relu puis écarté ; résumé borné sans l'objet) ;
`test_echo` → `changes` (clé) et `recent` (horodatage), pour les essais.

## Suppression d'une connexion et abonnements chez le fournisseur (décision du CTO, PR 5)

À la suppression d'une connexion (`Connections::delete`, route `DELETE /api/v1/connect/connections/{id}`) :

1. `fn::connect_connection_delete` (au nom de l'appelant) : état `deleted`, points d'arrivée
   retirés, abonnements d'interrogation supprimés (repris par la session système au nettoyage si
   l'appelant n'a pas `connect.webhook.manage`) ;
2. **abonnements de ses points d'arrivée supprimés chez le fournisseur d'abord**
   (`Webhooks::teardown_connection` : `fn::connect_webhook_teardown_list`, contexte
   `fn::connect_webhook_call_prepare({ teardown: true })` d'une connexion supprimée dont les
   secrets sont encore en place, schéma de l'abonnement : arrêt du canal `watch` de Google,
   suppression de l'abonnement Microsoft Graph, du point d'arrivée Stripe créé par l'API), **au
   mieux** : chaque issue est notée au journal (`webhook.remote_delete`) et comptée
   (`WebhookStats` : `remote_deleted`, `remote_delete_failed`, information de la sonde), un échec
   n'empêche jamais la suite ;
3. un échec est confié aux **reprises** (PR A5, plan §5.5) : `fn::connect_connection_cleanup_hold`
   garde alors le jeton (`cleanup_until`, 7 jours au plus après la suppression : ni révocation ni
   destruction ; secrets de signature des points détruits aussitôt) et la connexion est rendue
   ainsi ; la tâche `connect.purge` reprend les suppressions puis, à leur fin (ou à l'échéance de
   la garde), révoque le jeton au mieux et détruit les secrets (« Reprise des suppressions chez le
   fournisseur (PR A5) ») ;
4. sinon révocation du jeton au mieux chez le fournisseur, puis destruction aussitôt des secrets
   (connexion et points d'arrivée), comme avant.

La suppression reste rejouable tant que les secrets ne sont pas détruits (abonnements, garde,
révocation et destruction retentés ; pendant la garde, rien de plus). Le retrait d'un seul point
d'arrivée (`DELETE /api/v1/connect/endpoints/{id}`) note aussi son issue au journal, la compte et,
en échec, ouvre une reprise. La destruction des secrets restés en place par
`fn::connect_purge_due` (après une suppression interrompue) ne rappelle pas le fournisseur ; elle
attend la fin de la garde d'un jeton gardé.

## Reprise des suppressions chez le fournisseur (PR A5)

Plan §5.5 et §15 point 4 (jeton gardé jusqu'à la fin des reprises, 7 jours au plus : validé par le
CTO le 2026-12-01).

1. **Ouverture** : quand la suppression d'un abonnement chez le fournisseur échoue au retrait d'un
   point d'arrivée ou à la suppression d'une connexion (abonnement en service par
   `fn::connect_webhook_remote_delete_record` avec `retry` ; ancien abonnement d'une rotation par
   `fn::connect_webhook_previous_removed` sur un point retiré ou expiré, issue `deferred` au lieu
   de l'abandon), une ligne `connect_remote_cleanup` est écrite dans la même transaction que le
   journal, **avant** la destruction des secrets : schéma et options d'abonnement du déclencheur
   (gardés : un déclencheur retiré d'une version suivante se supprime encore), configuration du
   point, identifiant et ressource chez le fournisseur, premier essai compté, prochain dans
   5 minutes, échéance dans 7 jours ; une seule par point et par abonnement ;
2. **Reprise** (tâche `connect.purge`, toutes les heures, `Webhooks::retry_remote_cleanups`) :
   `fn::connect_remote_cleanup_due` abandonne d'abord les reprises échues et rend les connexions à
   finir ; puis `fn::connect_remote_cleanup_claim` réserve sous bail à génération (5 minutes)
   **une** reprise due, juste avant son appel (20 par passe au plus ; aucune réservation n'échoit en
   attendant son tour derrière un appel lent), dont la connexion a encore son jeton (active, en erreur de renouvellement, ou supprimée au jeton
   gardé ; à réautoriser ou révoquée : attente jusqu'à l'échéance), avec le contexte de l'appel
   (même forme qu'à la suppression d'une connexion, sans nouveau contrôle des droits de l'auteur :
   la suppression a été autorisée au retrait) ; l'abonnement est supprimé en Rust par son schéma
   (`subscriptions::delete`, déjà absent chez le fournisseur : réussi), puis
   `fn::connect_remote_cleanup_record` note l'issue sous la garde de génération
   (`CONNECT_CLEANUP_FENCED` : rien d'écrit) : réussite, ligne supprimée ; échec, essai compté,
   prochain après un recul exponentiel (5 minutes doublées, 24 heures au plus) ; essai suivant
   au-delà de l'échéance, ou échéance passée sans essai possible : **abandon** (journal
   `webhook.remote_cleanup_abandon`, événement `connect.webhook.remote_cleanup_failed`, code
   `CONNECT_CLEANUP_EXHAUSTED`, ligne supprimée). Chaque essai est journalisé
   (`webhook.remote_delete`, `retry`, essais, code ; jamais d'adresse ni de secret) et compté ;
3. **Jeton gardé** : le jeton d'une connexion supprimée qui a des reprises n'est ni révoqué ni
   détruit ; il reste renouvelable (`fn::connect_refresh_claim` l'accepte pendant la garde ; un
   renouvellement en échec laisse la connexion supprimée) ; `fn::connect_connection_secret_destroy`
   et `fn::connect_purge_due` n'y touchent pas (`secrets_held`) ;
4. **Fin** : dès que la dernière reprise d'une connexion gardée est finie ou abandonnée, ou à
   l'échéance de la garde, la connexion est rendue (`released`) et la même purge la révoque au
   mieux chez le fournisseur puis détruit ses secrets (`Connections::finish_held`) ; les reprises
   restantes à l'échéance sont abandonnées. Sonde : reprises à faire (information) et en retard de
   plus de 2 heures (« dégradé » : la tâche ne tourne plus).

## Adresses paramétrées et GraphQL (PR A2)

Plan §4.9, §4.11, §5.2 et §5.2 bis (décisions L42, L44).

**Gabarits d'adresses.** L'adresse de base et les adresses d'autorisation, de jeton et de
révocation d'un connecteur peuvent porter des étiquettes `{nom}`
(`https://{shop}.myshopify.com/admin`, `https://login.microsoftonline.com/{tenant}/…`),
déclarées par `address_labels` de l'en-tête avec leur source et leurs règles au format du Core
(guide : [`CONNECTORS.md`](CONNECTORS.md) §3) :

| Source | Valeur | Vérifiée | Gardée |
| :--- | :--- | :--- | :--- |
| `config` | saisie à la création d'une connexion (`config`) ou au début d'une autorisation (`config` de `fn::connect_oauth_begin`, route `oauth/start`) | par `fn::connect_address_check` (moteur du Core) | `connect_connection.address`, retirée de `config`, fixée ensuite (fonction et garde de la table) |
| `app` | réglage de l'application OAuth (`settings`) | à la création de la connexion ; absente : `CONNECT_TENANT_REQUIRED` | dans l'application, lue à chaque appel |
| `token` | lue par Rust au pointeur déclaré dans la réponse du point de jeton | par `fn::connect_oauth_address_check` avant tout usage des jetons (une réautorisation refusée garde les jetons rangés), puis `fn::connect_oauth_complete` | `connect_connection.address` (relue à chaque réautorisation) |

Chaque contexte remis à Rust porte les valeurs (`address`) : préparation d'un appel et cycle de
vie des abonnements (`fn::connect_call_context`), début et retour d'une autorisation,
`fn::connect_definition_auth` (avec `connection` : renouvellement, révocation). Rust remplace
les étiquettes en un seul endroit (`lyxal_connect::address::resolve`), contrôle chaque valeur
(label DNS dans l'hôte ; caractères non réservés, ni `.` ni `..`, dans le chemin) puis l'hôte
obtenu contre les hôtes déclarés ; une valeur absente ou refusée rend
`CONNECT_ADDRESS_LABEL_INVALID` (le nom de l'étiquette, jamais sa valeur), un hôte non déclaré
`CONNECT_DESTINATION_FORBIDDEN`. Rien n'est envoyé.

**Connexion d'application Microsoft.** Moyen `oauth2_client_credentials` du connecteur
`microsoft` : point de jeton du locataire de l'application (`settings.tenant`, GUID ou nom de
domaine), portée `https://graph.microsoft.com/.default` (droits d'application de Graph), jeton
gardé en mémoire par nœud ; essai et « qui suis-je » propres au moyen (`GET /organization` :
compte extérieur = le locataire). La route `POST /api/v1/connect/connections` crée une telle
connexion sans identifiant propre (`app` désigne l'application), puis l'essaie et l'active.

**HTTP générique.** Le nom de l'en-tête de la clé peut être choisi par la connexion
(`config.key_header`, déclaré par `header_config` du moyen `api_key_header`) : nom en
minuscules contrôlé par le Core, en-têtes réservés refusés par Rust au moment de l'appel, et
refusé dans les en-têtes de la requête.

**OAuth 2.0 du connecteur HTTP générique** (plan §5.2, accord du CTO du 2026-12-02). Moyens
`oauth2_code` et `oauth2_client_credentials` du connecteur `http`, sans adresse déclarée par le
paquet (`CONNECT_OAUTH_URLS_FORBIDDEN` à la publication). Chaque connexion a son **application
propre** (`connect_app.dedicated`), créée avec elle :

* **Création** : `fn::connect_app_create` (droit `connect.app.manage`, organisation exigée)
  vérifie les réglages par le moteur du Core (`fn::connect_app_chosen_check` : `authorize_url`,
  `token_url` exigée, `revoke_url` en HTTPS ; `scopes`, `scope_separator`, `client_auth`, `pkce`,
  `account_id_pointer`, `account_label_pointer` ; clés inconnues refusées), puis chaque hôte
  contre `http_allowed_hosts` et `http_denied_hosts` (`CONNECT_DESTINATION_FORBIDDEN`). Le secret
  client est rangé par `Connections::create_dedicated_app` (sorte `oauth_client`, `lyxal_connect`
  seul consommateur). Les routes `POST /api/v1/connect/connections` (`client_credentials`) et
  `POST /api/v1/connect/oauth/start` (`oauth2_code`) la créent depuis l'objet `oauth` du corps
  (`client_id`, `client_secret` et les réglages), et la retirent si la connexion ou le parcours
  est refusé (`fn::connect_app_discard`).
* **Une seule connexion** : `fn::connect_connection_create` et `fn::connect_oauth_begin`
  (paramètre `app`, exigé pour une nouvelle connexion du connecteur `http`, refusé ailleurs)
  refusent une application déjà servie (`CONNECT_APP_IN_USE`), et `fn::connect_oauth_complete`
  le contrôle de nouveau au retour (deux parcours ouverts avec la même application libre : le
  second conclu est refusé, issue notée, jetons détruits par l'hôte) ; la connexion réserve son
  application (`connect_connection.dedicated_app`, recopiée tant qu'elle n'est pas supprimée,
  index unique `connect_connection_dedicated_app` : deux écritures simultanées ne passent pas
  toutes les deux) ; jamais choisie par `fn::connect_app_choose`. Une réautorisation garde
  l'application de la connexion.
* **Adresse de base** : une nouvelle connexion `oauth2_code` du connecteur `http` reçoit sa
  configuration (`config.base_url`) au début de l'autorisation (`config` de
  `fn::connect_oauth_begin`, route `oauth/start`), vérifiée comme à la création d'une connexion,
  gardée dans le parcours (`connect_oauth_session.config`) et recopiée par la connexion créée ;
  une réautorisation garde la configuration de la connexion.
* **Réglages fixés** : modification refusée par `fn::connect_app_update` et par la garde de la
  table (une autre adresse de jeton recevrait les jetons de renouvellement).
* **Moyen effectif** : `fn::connect_oauth_entry` complète le moyen déclaré par les réglages de
  l'application (adresses, portées permises et demandées, séparateur, authentification du
  client, PKCE, pointeurs du compte extérieur, compte par défaut `app:<clé>` sans pointeur) et
  **relit les hôtes permis à chaque usage** (début d'autorisation, préparation d'un appel,
  `fn::connect_definition_auth` pour l'échange du code, le renouvellement et la révocation).
* **Appels** : Rust appelle les points de jeton et de révocation saisis en **destination choisie**
  de `lyxal_outbound` (`Endpoints::oauth_point`, `OAuthPoint::destination` : seul l'hôte saisi
  permis, résolution vérifiée et épinglée, réseaux internes et adresses de métadonnées refusés,
  aucune redirection, adresse jamais dans une erreur ni un journal) ; un refus du contrôle rend
  `CONNECT_DESTINATION_FORBIDDEN`, rien n'étant parti. L'adresse d'autorisation saisie (où va le
  navigateur) est relue en HTTPS (`Endpoints::authorize_endpoint`).
* **Suppression** : l'application part avec la connexion, secret client détruit aussitôt
  (`fn::connect_connection_secret_destroy`, après la révocation au mieux) ; une application jamais
  servie est retirée par `connect.purge` après un jour.

**GraphQL.** Corps déclaré `graphql` : document **littéral** d'une seule opération (`query` ou
forme abrégée pour une lecture, `mutation` pour une écriture : contrôlé par Rust, fragments
permis), variables en gabarit lié aux entrées, `operation_name` ; envoyé en `POST` JSON
`{ query, variables, operationName }`. Pagination `graphql_cursor` (`pageInfo.endCursor`,
`hasNextPage` ; le curseur va dans la variable déclarée). Style d'erreur `graphql_errors` :
`errors` non vide (débit `THROTTLED`, identifiants `UNAUTHENTICATED`, sinon refus), `userErrors`
non vides d'une mutation au pointeur `user_errors` (refus avec le code du premier), attente
calculée par le coût (`extensions.cost`) quand `Retry-After` manque. Aucun document n'est
construit à l'exécution.

## Compte de service Google (PR A3)

Plan §5.3 et §5.3 bis. Moyen `oauth2_jwt_bearer` du connecteur `google` : point de jeton
déclaré `https://oauth2.googleapis.com/token`, portées par défaut `openid` et `email`.

* **Création** (`Connections::create_service_account`, route `POST /api/v1/connect/connections`
  avec `auth_mode: "oauth2_jwt_bearer"`, `credentials.service_account_key` : texte ou objet du
  fichier JSON, `subject`, `scopes`) : la clé est lue en Rust (`type` = `service_account`,
  `client_email`, `private_key_id`, clé RSA importée par `lyxal_crypto` ; sinon
  `CONNECT_SERVICE_ACCOUNT_INVALID`, 16 Kio au plus ; `token_uri` et les autres champs du fichier
  jamais lus) ; `fn::connect_connection_create` reçoit l'adresse du compte et l'identifiant de la
  clé (`service_account`, vérifiés par le moteur du Core : `CONNECT_SERVICE_ACCOUNT_INVALID`),
  l'utilisateur incarné (`subject`, adresse, délégation à l'échelle du domaine) et les portées
  (parmi les portées par défaut du moyen et celles des opérations du connecteur :
  `CONNECT_SCOPE_UNKNOWN`), avec le droit `connect.connection.manage` ; la connexion naît
  `pending` avec `service_account` (`{ client_email, key_id, subject }`, type objet littéral `READONLY` : une
  connexion par utilisateur délégué) et ses portées. La clé est rangée dans `lyxal_secrets`
  (sorte `private_key`, `{ client_email, private_key_id, private_key }`, `lyxal_connect` seul
  consommateur) ; un rangement en échec retire la connexion. Rien de la clé n'entre en base.
* **Jeton** (`ConnectClient`) : assertion RS256 (`lyxal_outbound::jwt_bearer_assertion`, signée
  par `lyxal_crypto::RsaSigningKey::sign_rs256` : `iss` = adresse du compte, `kid`, `sub` =
  utilisateur incarné, `scope` = portées de la connexion, `aud` = point de jeton déclaré, une
  heure) échangée par `lyxal_outbound::jwt_bearer` au point de jeton déclaré (régime fixe) ; jeton
  gardé en mémoire par nœud jusqu'à son échéance moins une minute, jamais écrit ; redemandé une
  fois après un `401`. Clé illisible ou d'un autre compte : `CONNECT_SECRET_UNAVAILABLE`. Refus du
  point de jeton : `unauthorized_client`, `invalid_scope`, `access_denied` (délégation ou portées
  non accordées) en `CONNECT_SCOPE_MISSING`, autres en `CONNECT_REMOTE_AUTH_FAILED`, destination
  refusée en `CONNECT_DESTINATION_FORBIDDEN`.
* **Portées** : une opération, un déclencheur par interrogation ou un point d'arrivée qui demande
  une portée absente de la connexion est refusé avant tout appel (`CONNECT_SCOPE_MISSING`), comme
  pour une connexion OAuth par code.
* **Essai et activation** : opération « qui suis-je » (`userinfo`) ; compte extérieur =
  l'utilisateur incarné, ou le compte de service lui-même sans délégation.
* **Révocation, suppression** : aucune révocation chez le fournisseur (aucun jeton rangé ; la clé
  se retire dans la console Google) ; la suppression détruit aussitôt la clé dans le coffre-fort.

## Compteurs d'utilisation et mesures (PR A6)

**Mesures du nœud** (`ConnectMetrics`, en mémoire, remises à zéro au démarrage) : exportées par
`lyxal-server` dans `GET /metrics` (section `connect`, même mécanisme que `infra`). Elles
comptent :

* les appels par connecteur, service, opération, version et classe d'issue (`succeeded`,
  `refused`, `rate_limited`, `unavailable`, `auth_failed`, `outcome_unknown`, `failed`), avec la
  somme et le maximum des durées de chaque étape (préparation, identifiants, requête, réponse,
  HTTP) et les octets envoyés et reçus ; 10 000 séries au plus (au-delà : `calls_series_dropped`) ;
* les appels refusés avant la préparation, par code (`calls_unprepared`, 200 codes au plus) ;
* les renouvellements de jeton (`refreshed`, `fenced`, `superseded`, `failed`) ;
* les webhooks reçus et refusés (compteurs partagés avec la sonde) ;
* les passes d'interrogation (`done`, `fenced`, `failed`, éléments signalés, curseurs repris) ;
* l'état des compteurs en attente d'écriture (`usage`).

Aucune donnée personnelle ni aucun secret : ni organisation, ni connexion, ni adresse, ni compte
extérieur dans les mesures.

**Compteurs par organisation** (`connect_usage`) : chaque appel de `ConnectClient::execute` et
chaque essai d'une connexion est ajouté en mémoire au total du nœud (`UsageLedger`, clé jour UTC,
organisation, connexion, service). Le worker `lyxal_connect:connect.usage_flush` (`UsageWorker`,
un par nœud, supervisé par `lyxal_runtime`, criticité facultative) écrit ces totaux une fois par
minute par `fn::connect_usage_flush` (session système, lots de 500, `UPSERT` qui ajoute aux
compteurs du jour : jamais une écriture par appel) et une dernière fois à l'arrêt du worker ;
`lyxal-server` écrit encore le reste une fois les requêtes HTTP drainées (`stop_all`, donc l'arrêt
du worker, a lieu dès le signal, avant la fin des requêtes en cours). **Écriture rejouable sans
double compte** : chaque lot porte un identifiant (UUID v7) tiré par le nœud et gardé, avec son
contenu, tant que la base ne l'a pas confirmé ; `fn::connect_usage_flush` l'inscrit dans
`connect_usage_batch` dans la même transaction que les ajouts. Après une panne de transport ou un
délai (issue inconnue : la base a pu ajouter le lot sans que la réponse arrive), le lot est
renvoyé tel quel à la minute suivante ; déjà inscrit, il n'ajoute rien (`replayed`). Un lot
refusé par la fonction (code métier) est écarté et compté (`discarded`), pour ne pas bloquer les
suivants. Une écriture à la fois par nœud. 100 000 totaux au plus en attente, lots non confirmés
compris (au-delà : `dropped`). Lots inscrits gardés 7 jours (purge par `fn::connect_purge_due`,
`usage_batches`).

Classes des compteurs : **réussi** ; **refusé** — aucune requête n'est partie chez le
fournisseur (droits, état, portées, entrées, identifiants, destination refusée, fonction du
connecteur, nom introuvable ou connexion impossible : `OutboundError::is_unsent`) ; **en échec** — une requête est partie (réponse d'erreur, débit, panne, issue
inconnue). Un appel refusé avant la préparation n'est compté pour l'organisation que si le code
n'est ni `CONNECT_INVALID_PARAMETERS` ni `CONNECT_CONNECTION_NOT_FOUND`, sous le service `""` ;
la fonction écarte de toute façon un total dont la connexion n'appartient pas à l'organisation
(`skipped`).

Lecture : `fn::connect_usage_list({ tenant, from, to, connection, connector, limit, start })`,
droit `connect.audit.read` ; période en jours UTC (30 derniers jours par défaut, 400 au plus :
`CONNECT_USAGE_RANGE_INVALID`), lue par plage de clés de l'organisation ; rend les lignes du plus
récent au plus ancien, leur nombre et les totaux de la période. Conservation :
`usage_retention_days` (installation, 400 jours par défaut), purge par `fn::connect_purge_due`
(tâche `connect.purge`).

## Authentifications du catalogue (PR A7)

Plan §5.7 et §5.7 bis. Trois moyens ajoutés à la liste fermée (`Schemes::auth`) et deux façons
de les appliquer (`Schemes::apply`, remise à `fn::connect_definition_check` avec les moyens) ;
leur déclaration est contrôlée par `ConnectorPackage` (`src/composite.rs`) et par
`fn::connect_definition_check`.

* **Installation d'application GitHub** (`github_app_installation`, `apply: "bearer"`) : le moyen
  déclare `token_url`, gabarit dont une étiquette `config` désigne l'installation
  (`…/app/installations/{installation_id}/access_tokens`), sans adresse d'autorisation ni de
  révocation ni portée (`CONNECT_OAUTH_URLS_REQUIRED`, `CONNECT_OAUTH_URLS_FORBIDDEN`), jamais à
  adresse choisie. **Création** (`Connections::create_app_installation`, route
  `POST /api/v1/connect/connections` avec `credentials.app_id`, `credentials.private_key` en PEM
  PKCS#8 `BEGIN PRIVATE KEY` ou PKCS#1 `BEGIN RSA PRIVATE KEY` (la forme téléchargée chez GitHub)
  et `config.installation_id`) : clé importée par `lyxal_crypto` (`RsaSigningKey::import_pkcs8`,
  sinon `import_pkcs1` ; 16 Kio au plus ; illisible : `CONNECT_APP_KEY_INVALID`, rien n'est
  écrit) et toujours rangée en PEM PKCS#8 (`export_pkcs8`), jamais sous la forme saisie ;
  `fn::connect_connection_create` reçoit l'identifiant de l'application (`app_installation`,
  numéro ou identifiant client `Iv…`, règle `regex` du Core : `CONNECT_APP_KEY_INVALID`), avec le
  droit `connect.connection.manage` (la clé d'une application signe pour toutes ses
  installations) ; la connexion naît `pending` avec `app_installation` (`{ app_id }`, objet
  littéral `READONLY`) et l'installation gardée à part (`address`, fixée à la création). La clé
  est rangée dans `lyxal_secrets` (sorte `private_key`, `{ app_id, private_key }`). **Jeton**
  (`ConnectClient`) : JWT RS256 de l'application (`lyxal_outbound::auth::github_app::app_jwt`,
  signé par `lyxal_crypto::RsaSigningKey::sign_rs256` : `iss` = identifiant de l'application,
  `iat` une minute dans le passé, `exp` neuf minutes après) échangé par
  `lyxal_outbound::auth::github_app::installation_token` au point de jeton déclaré, rempli et
  contrôlé contre les hôtes du connecteur (régime fixe) ; jeton d'installation gardé en mémoire
  par nœud jusqu'à son échéance moins une minute, jamais écrit, redemandé une fois après un `401`.
  Clé illisible ou d'une autre application : `CONNECT_SECRET_UNAVAILABLE` ; refus de GitHub :
  `CONNECT_REMOTE_AUTH_FAILED`. Aucune révocation chez le fournisseur ; la suppression détruit
  aussitôt la clé.
* **Clé composée** (`composite_key`) : le moyen déclare `parts` (2 à 4 noms) et `headers` (1 à 4
  `{ name, template }`, gabarits à étiquettes `{partie}` ; `authorization` permis, en-têtes
  réservés et AWS refusés) ; exemples : `Authorization: {login}:{secret_key}` (Qonto), deux
  en-têtes à un secret chacun. **Création** (`Connections::create_with_credentials` avec
  `StaticCredentials::Composite`, route avec `credentials.parts`) : valeurs contrôlées en Rust
  (aucun caractère de contrôle, 4 Kio au plus : `CONNECT_INVALID_PARAMETERS`, jamais la valeur
  dans l'erreur), noms des parties remis à `fn::connect_connection_create`
  (`credential_parts`), qui les compare aux parties déclarées par le moteur du Core ; parties
  rangées ensemble (sorte `api_key`, `{ parts }`). **Appel** : en-têtes remplis par Rust et
  appliqués en en-têtes sensibles (`lyxal_outbound::Auth::Headers`), refusés aux descriptions de
  requête.
* **Signature AWS SigV4** (`aws_sigv4`) : le moyen déclare `service` et `region` (littérale ou
  `{étiquette}` de source `config` ou `app`, contrôlée par les règles du connecteur puis comme une
  région). **Création** (`StaticCredentials::Aws`, route avec `credentials.access_key_id`,
  `secret_access_key` et `session_token` facultatif) : rangés ensemble (sorte `api_key`).
  **Appel** : `lyxal_outbound` signe chaque essai (`Auth::AwsSigV4`, `src/auth/sigv4.rs` :
  requête canonique, chaîne de clés HMAC-SHA256 par `lyxal_crypto::sign_external_hmac_sha256`,
  empreintes par `lyxal_crypto::sha256_hex`, en-têtes `x-amz-date`, `x-amz-security-token`,
  `x-amz-content-sha256` pour `s3`, `authorization`) ; la requête part sous sa forme canonique
  (paramètres triés et encodés comme signés) ; ces en-têtes sont refusés aux descriptions de
  requête.
* **Reportés** (plan §5.7, §10.4) : OAuth 1.0a (signature HMAC-SHA1 absente de `lyxal_crypto`) et
  certificat client TLS ; décision du CTO du 2026-12-23 : OAuth 1.0a non, certificat client TLS pas maintenant.

## Jeton de session et gabarit de l'en-tête du jeton (lot M1)

Plan §17.4.1 et §17.4.2 (décisions L47 et L48). Un moyen ajouté à la liste fermée
(`Schemes::auth` : `session`) et une clé commune aux moyens appliqués en `bearer`
(`token_template`) ; leur déclaration est contrôlée par `ConnectorPackage` (`src/session.rs`)
et par `fn::connect_definition_check`. Aucun code d'erreur nouveau, aucune table, aucun champ,
aucune fonction publique SurrealQL nouvelle ; `lyxal_crypto` n'est pas touché.

* **Gabarit de l'en-tête du jeton** (`token_template`) : clé d'un moyen `bearer`, `oauth2_*`,
  `github_app_installation` ou `session` appliqué en `bearer` ; 256 octets au plus, exactement
  une étiquette `{token}` (`composite::template_parts`) ; absent : `Bearer {token}`. À l'appel,
  `apply` de `src/client.rs` compose la valeur (`session::authorization`) et la remet en en-tête
  sensible (`lyxal_outbound::Auth::Headers`) ; un gabarit refusé arrête l'appel
  (`CONNECT_REQUEST_INVALID`), jamais un repli sur `Bearer`.
* **Jeton de session** (`session`, `apply: "bearer"` ou `api_key_header` avec `header`) : le
  moyen déclare `parts` (1 à 4 noms), `login` (`url`, `body` JSON ou formulaire dont les
  feuilles sont des littéraux, `secret.<partie>` ou `config.<champ>`, `headers` facultatifs,
  pointeurs `token`, `expires_in` ou `expires_at`, `ttl_seconds` de 60 à 86 400) et `logout`
  facultatif (`POST` ou `DELETE`) ; forme complète : [`CONNECTORS.md`](CONNECTORS.md) §8.1. À la
  publication : `login` exigé (`CONNECT_OAUTH_URLS_REQUIRED`), ni point OAuth ni portée
  (`CONNECT_OAUTH_URLS_FORBIDDEN`), hôtes de `login.url` et `logout.url` déclarés
  (`CONNECT_HOST_NOT_DECLARED`), jamais à adresse choisie, `login` et `logout` refusés aux autres
  moyens (`CONNECT_AUTH_MODE_UNSUPPORTED`).
  **Création** (`Connections::create_with_credentials` avec `StaticCredentials::Composite`,
  route `POST /api/v1/connect/connections` avec `credentials.parts`) : valeurs contrôlées en
  Rust (non vides, 4 Kio au plus, aucun caractère de contrôle : `CONNECT_INVALID_PARAMETERS`,
  jamais la valeur dans l'erreur), noms des parties remis à `fn::connect_connection_create`
  (`credential_parts`), qui les compare aux parties déclarées par le moteur du Core ; **toutes**
  les parties sont rangées ensemble dans `lyxal_secrets` (sorte `api_key`, `{ parts }`), même un
  identifiant : aucune n'est en base. La connexion naît `pending` et s'active par son opération
  d'essai, comme une clé.
  **Jeton** (`ConnectClient::session_token`) : parties lues dans `lyxal_secrets`, appel de
  connexion composé (`session::compose_login` ; corps en `SecretBytes`, en-têtes sensibles) et
  envoyé par `lyxal_outbound::auth::session::login` au point déclaré, rempli et contrôlé contre
  les hôtes du connecteur (destination déclarée ; écriture reprise sur `429` seulement, jamais rejouée sur une issue inconnue) ; corps JSON écrit dans une réserve calculée à sa taille exacte, valeurs échappées comprises (aucune copie d'une valeur saisie par un agrandissement ; corps refusé au-delà de `lyxal_crypto::MAX_SECRET_BYTES`) ; jeton lu au pointeur,
  gardé **en mémoire par nœud** jusqu'à son échéance (durée lue plafonnée par `ttl_seconds`)
  moins une minute, ou moins la moitié de sa durée s'il vit moins de deux minutes ; jamais
  écrit. Le jeton gardé est lié à l'**identité de son appel de connexion** : empreinte BLAKE3
  (`lyxal_crypto`, `session::login_identity`) des champs de configuration que le corps de `login`
  lit ; une configuration modifiée fait oublier le jeton et refait l'appel de connexion (l'ancien
  jeton n'est pas déconnecté : il expire seul chez le fournisseur). Les étiquettes d'adresse sont
  fixées à la création ; les parties saisies n'entrent pas dans cette identité : aucune fonction
  ne les remplace sur une connexion existante, et la préparation d'un appel ne rend pas de
  version du secret. Le jeton, son identité et son échéance sont **une seule entrée**
  (`SessionGuards`, par connexion), lue d'une seule prise de verrou dans le chemin rapide comme
  sous le verrou de connexion : un jeton gardé sous une autre identité (appel préparé avec une
  configuration plus récente) n'est jamais rendu à un appel préparé avec l'ancienne. Après un
  `401`, le jeton refusé est oublié et redemandé **une fois**, dans le budget d'essais. Deux gardes par connexion et par nœud : **un seul appel de connexion à la fois**
  (verrou asynchrone ; les appels simultanés attendent et prennent le jeton obtenu) et **recul
  après des identifiants refusés** (5 minutes, doublées jusqu'à 1 heure : l'appel rend
  `CONNECT_REMOTE_AUTH_FAILED` sans rien envoyer ; remis à zéro par une connexion acceptée).
  Refus du fournisseur : `CONNECT_REMOTE_AUTH_FAILED` ; réponse sans jeton au pointeur :
  `CONNECT_RESPONSE_INVALID` ; `429` : `CONNECT_REMOTE_RATE_LIMITED` ; `5xx` ou panne de
  réseau : `CONNECT_REMOTE_UNAVAILABLE` ; hôte refusé : `CONNECT_DESTINATION_FORBIDDEN` ;
  parties illisibles : `CONNECT_SECRET_UNAVAILABLE`. Ni valeur saisie, ni jeton, ni adresse dans
  une erreur, un journal, un événement ou une mesure.
  **Déconnexion** (`Connections` avec `with_client`, `ConnectClient::session_logout`) : à la
  révocation et à la suppression d'une connexion, à la place de la révocation d'un jeton OAuth,
  l'appel `logout` déclaré est fait au mieux avec le jeton que **ce nœud** garde (moyen lu par
  `fn::connect_definition_auth`, sorte `session`) ; sans jeton gardé ou sans `logout`, rien
  n'est envoyé (`unsupported` au journal) ; le jeton gardé et les gardes sont oubliés dans tous
  les cas, puis les parties sont détruites comme tout secret de connexion.
* **Connecteur d'essai** `test_auth` : moyen `bearer` à gabarit `Lyxal-Auth {token}` et moyen
  `session` (parties `public_key` et `secret_key`, champ `account` de la configuration,
  déconnexion `DELETE`), cas enregistrés `me_get.json`, `me_get.session.json`,
  `note_create.json` et `note_create.session.json`.
* **Non fait dans ce lot** : jeton de session partagé entre nœuds (plan §17.13 point 3, à
  décider sur preuve aux essais réels), signature HTTP (M3), corps XML d'un appel de connexion
  (plans DSN et DPAE).

## En-têtes secrets joints à un jeton (lot M2)

Plan §17.4.3 (décision L49). Aucun moyen nouveau, aucun schéma nouveau, aucun code d'erreur,
aucune table, aucun champ, aucune fonction publique SurrealQL nouvelle ; `lyxal_crypto` n'est
pas touché.

* **Déclaration** : un moyen `oauth2_client_credentials` ou `session` peut déclarer `parts`
  (valeurs saisies) et `headers` (`{ name, template, encoding }`) posés **en plus** de son
  jeton (Chorus Pro : jeton OAuth de PISTE et en-tête `cpro-account` ; Bridge : identifiants du
  client et jeton d'utilisateur). Contrôle du paquet (`src/composite.rs`) : 1 à 4 en-têtes,
  noms en minuscules, ni réservés ni AWS, **jamais `authorization` ni l'en-tête du jeton**,
  gabarits aux parties déclarées, chaque partie utilisée (pour `session`, par l'appel de
  connexion ou par un en-tête joint), jeton appliqué en `bearer` ou en `api_key_header` ;
  `oauth2_client_credentials` : `parts` (1 à 4 noms) et `headers` déclarés ensemble. Les autres
  moyens (`oauth2_code` compris) refusent `parts` et `headers`. À la publication
  (`fn::connect_definition_check`) : forme des parties et des en-têtes vérifiée par
  `lyxal_core`, `parts` et `headers` refusés aux autres moyens et, pour
  `oauth2_client_credentials`, à un connecteur à adresse choisie
  (`CONNECT_AUTH_MODE_UNSUPPORTED`).
* **Encodage** (`"encoding": "base64"`, liste fermée `composite::ENCODINGS`) : la valeur
  composée est encodée en Base64 standard avec remplissage (crate `base64`, déjà employée par
  les encodeurs de corps : un encodage, pas une primitive cryptographique). Valable pour tout
  en-tête composé : en-têtes joints, clé composée, `login.headers` d'un moyen `session`.
* **Création** (`Connections::create_with_credentials` avec `StaticCredentials::Composite`,
  route `POST /api/v1/connect/connections` avec `credentials.parts`) : pour une connexion
  d'application dont le moyen déclare des parties, valeurs contrôlées en Rust comme celles d'un
  moyen `session` (non vides, 4 Kio au plus, aucun caractère de contrôle), noms remis à
  `fn::connect_connection_create` (`credential_parts`), qui les **exige** et les compare aux
  parties déclarées ; un moyen qui n'en déclare pas les refuse. **Rangement** : les parties
  sont rangées dans `lyxal_secrets` au `secret_path` de la connexion (sorte `api_key`,
  `{ parts }`), chemin que ce moyen laissait vide (le secret client est celui de l'application,
  le jeton vit en mémoire) : aucun champ nouveau, destruction avec la connexion par le chemin
  existant.
* **Appel** (`ConnectClient`, `CallCredentials::Joined`) : les parties sont lues dans
  `lyxal_secrets` **à chaque appel** (un aller-retour, jamais gardées en mémoire d'un appel à
  l'autre : rien à lier à une identité ; une lecture à la fois par connexion et par nœud,
  `PartsReads`, parce que deux lectures simultanées du même secret se gênent dans le
  coffre-fort), le jeton vient de son cache ; `apply` remet un seul
  `lyxal_outbound::Auth::Headers` : l'en-tête du jeton (`authorization` au gabarit
  `token_template`, sinon `Bearer <jeton>` ; ou l'en-tête `header`), puis les en-têtes composés,
  tous sensibles. Après un `401`, le jeton est renouvelé **sans relire les parties** (celles de
  l'appel sont reprises). Les en-têtes joints sont refusés aux descriptions de requête
  (`composite::secret_headers`). L'appel de connexion et la déconnexion d'un moyen `session`
  ne portent que ce que `login` et `logout` déclarent. Chaque valeur composée est écrite dans un
  tampon réservé à sa taille exacte (refus au-delà de `lyxal_crypto::MAX_SECRET_BYTES`).
* **Connecteur d'essai** `test_auth` : moyen `oauth2_client_credentials` (parties `login` et
  `password`, en-tête `x-account` de gabarit `{login}:{password}` encodé en Base64) et en-tête
  `x-client-id` joint au jeton du moyen `session` ; essais `tests/it/joined.rs`.
* **Non fait dans ce lot** : connecteurs Chorus Pro et Bridge (livrés au lot CM2, section
  suivante), remplacement des
  parties d'une connexion existante (aucune fonction ne le fait), en-têtes joints à un jeton
  `oauth2_code`, signature HTTP (M3).

## Signature HTTP des requêtes (lot M3)

Plan §17.4.4 (décision L50, validée par le CTO le 2026-12-23) et §17.22. Un service peut exiger
que **chaque requête** soit signée par la clé privée de l'application, en plus du jeton
(Fintecture). **Aucune primitive nouvelle dans `lyxal_crypto`** : la signature est
`RsaSigningKey::sign_rs256` (RSASSA-PKCS1-v1_5 SHA-256, l'algorithme `rsa-sha256` du brouillon
« HTTP Signatures »), l'empreinte du corps `sha256`.

* **Déclaration** (`request_signature` d'un moyen, `src/signing.rs`) :
  `{ "scheme": "http_signature_rsa_sha256", "key_id": "app.client_id", "digest": "sha-256",
  "request_id_header": "x-request-id" }`. Famille `signature` des schémas spéciaux
  (`src/schemes.rs`, une valeur). Admis pour `oauth2_code` et `oauth2_client_credentials` d'un
  connecteur à hôtes déclarés ; listes fermées pour `key_id` (identifiant du client de
  l'application) et `digest` ; `request_id_header` facultatif, en minuscules, ni réservé ni
  posé par le moyen. Contrôlé par `ConnectorPackage` et, à la publication, par
  `fn::connect_definition_check` (forme par `lyxal_core`, `CONNECT_AUTH_MODE_UNSUPPORTED` pour
  un autre moyen ou une adresse choisie).
* **Clé de l'application** : `connect_app.signing_key_path` (`READONLY`,
  `connect/apps/<clé>/signing_key`) est posé à la création d'une application dont le connecteur
  déclare une signature ; `signing_key_configured` dit si la clé est rangée (changé en session
  système seulement, gardé par l'événement de la table ; projeté par `fn::connect_app_view`).
  La clé est remise à part : `Connections::store_app_signing_key` (route
  `PUT /api/v1/connect/apps/{id}/signing-key`, corps `{ private_key }`, droit
  `connect.app.manage` de l'appelant vérifié par `fn::connect_app_get`) lit un PEM PKCS#8 ou
  PKCS#1 (RSA de 2048 à 4096 bits, 16 Kio au plus) par `lyxal_crypto`
  (`RsaSigningKey::import_pkcs8`, `import_pkcs1` ; refus : `CONNECT_SIGNING_KEY_INVALID`, sans
  détail), la range en PEM PKCS#8 dans `lyxal_secrets` (sorte `signing_key`, fiche `restricted`
  du seul consommateur `lyxal_connect`), puis note l'état par
  `fn::connect_app_signing_key_stored` (session système). Une nouvelle clé remplace l'ancienne.
  La clé n'est jamais en base, dans un événement, un journal, une mesure ou une erreur.
* **Appel** (`ConnectClient`) : pour un moyen qui signe, l'application est lue en session
  système et la clé dans `lyxal_secrets` **à chaque appel** (jamais gardée en mémoire ; une
  lecture à la fois par application et par nœud). Application ou clé absente : appel refusé en
  `CONNECT_SIGNING_KEY_INVALID` avant tout envoi. Chaque requête authentifiée (opération, essai,
  « qui suis-je », y compris celui du retour d'un parcours OAuth) porte
  `lyxal_outbound::HttpSignature` ; la demande de jeton n'est pas signée.
* **Signature** (`lyxal_outbound::auth::http_signature`, calculée par `OutboundClient` à
  **chaque essai**) : en-têtes `Date` (IMF-fixdate de l'essai), `Digest: SHA-256=<Base64>` quand
  la requête a un corps (octets envoyés), identifiant de requête (UUID v4 par `OsRng`, le même
  pour les essais d'un envoi) et `Signature: keyId="…",algorithm="rsa-sha256",headers="(request-target)
  date [digest] [<en-tête>]",signature="<Base64>"`. Ces en-têtes sont refusés aux fonctions de
  requête du connecteur.
* **Suppression** : `fn::connect_app_delete` refuse (`CONNECT_INVALID_PARAMETERS`) tant que la
  clé est rangée ; `Connections::delete_app` (route `DELETE /api/v1/connect/apps/{id}`)
  détruit d'abord la clé (`fn::connect_app_signing_key_destroy`, session système :
  `CONNECT_APP_IN_USE` tant qu'une connexion non supprimée se sert de l'application ;
  destruction immédiate par `fn::secrets_consumer_secret_destroy`), puis le secret client
  (« Suppression d'une application » du lot CM3), puis supprime l'application au nom de
  l'appelant.
* **Connecteur d'essai** `test_auth` : moyen `oauth2_code` signé (`x-request-id`) ; cas
  enregistrés `me_get.signed` et `note_create.signed` (clé `signature` d'un cas, vérifiée au
  rejeu par la clé publique) ; essais `tests/it/signed.rs` (faux fournisseur qui vérifie chaque
  signature par `RsaPublicKey::verify_rs256`), `tests/authentifications.test.surql`.
* **Non fait dans ce lot** : signature de la demande de jeton et autre identifiant de clé que
  celui du client (la référence de Fintecture, lue au lot CM3, n'en demande pas), rotation avec chevauchement, cache de la
  clé par nœud, journal de l'enregistrement de la clé. Décisions hors plan, validées par le CTO le 2026-12-23 (délégation) : plan §17.22.

## Connecteur Fintecture (lot CM3)

Plan §17.12 (PR CM3) et §17.23 (décisions hors plan, validées par le CTO le 2026-12-23 (délégation)). Connecteur
`fintecture` (paiement par virement, « Pay by Bank »), que le lot M3 débloque, enregistré par la
release (`FINTECTURE` de `RELEASE_CONNECTORS`) ; aucun compte créé, aucun appel réel : tout ce
qui suit vient de la documentation publique et reste à confirmer aux essais réels. Aucune table,
aucun code d'erreur nouveau ; `lyxal_crypto` et `lyxal_core` ne sont pas touchés.

| Connecteur | Source | Opérations | Authentification |
| :--- | :--- | :--- | :--- |
| `fintecture` | 73 blocs OpenAPI 3.0.3 des pages de la référence publique (`doc.fintecture.com/reference`, version `3.0.0`, sans licence : **non recopiés**, empreinte notée) | 11 générées dans 3 services (`payments`, `settlements`, `transactions`), 62 exclues avec leur raison | `oauth2_client_credentials` : `POST /oauth/accesstoken`, identifiants en `Basic`, portée `pis`, champ de formulaire `app_id` (`token_params`) ; **et** signature HTTP de chaque requête par la clé privée RSA de l'application (`request_signature`, lot M3) |

* **Opérations** (`connectors/fintecture/`, catégorie `payment`) : session de paiement
  (`pis_connect_create`), demande de paiement (`pis_request_to_pay_create`), remboursement
  (`pis_refund_create`), modification d'un paiement (`pis_payment_update`), lecture et liste des
  paiements, des remboursements d'un paiement, des reversements et des transactions. Les quatre
  écritures sont **sensibles** ; Fintecture ne documente aucun en-tête d'idempotence : une
  écriture d'issue inconnue n'est jamais rejouée. Listes `{ data, links, meta }` suivies par
  l'adresse complète `links.next` (`next_url`) ; erreurs lues sur `/errors/0/code`
  (`invalid_digest`, `verification_failed`, `fraud_suspected`… dans `provider_code`). Essai :
  `pis_payment_list` ; pas de « qui suis-je », pas de déclencheur.
* **Aucun secret par une opération** : la demande et le renouvellement de jeton sont exclus
  (le jeton est demandé par le moyen) ; aucune entrée ni réponse décrite des 11 opérations ne
  porte de mot de passe, de clé, de jeton ni de secret (la « clé » de rapprochement
  `reconciliation.key` est un identifiant de regroupement).
* **Signature** : celle du lot M3, sans changement — `keyId` = `app_id` (identifiant du client),
  `rsa-sha256`, `(request-target) date [digest] x-request-id`. Elle est obligatoire en
  production : la clé se range sur l'application par
  `PUT /api/v1/connect/apps/{id}/signing-key` avant le premier appel
  (`CONNECT_SIGNING_KEY_INVALID` sinon). La demande de jeton n'est pas signée.
* **Champs supplémentaires de la demande de jeton** (`token_params`, `src/token_params.rs`,
  `CONNECTORS.md` §8.4) : Fintecture exige `app_id` dans le formulaire de la demande
  `client_credentials`, en plus du `Basic`. Un moyen `oauth2_client_credentials` d'un connecteur
  à hôtes déclarés déclare 1 à 4 champs `{ name, source }` ; **liste fermée des sources :
  `client_id`** (identifiant du client de l'application) — jamais le secret, jamais une valeur
  libre ni une entrée ; noms en minuscules, chiffres et `_`, distincts des champs de la demande.
  Contrôlé par `ConnectorPackage` et par `fn::connect_definition_check` (moteur du Core,
  `CONNECT_AUTH_MODE_UNSUPPORTED` pour un autre moyen ou une adresse choisie) ; envoyé par
  `lyxal_outbound::auth::oauth2::client_credentials` (paramètre `extra`, recontrôlé avant tout
  envoi). Sans déclaration, la demande est inchangée. Un texte fixe du connecteur (`value`) et le moyen
  `oauth2_code` sont admis depuis le lot F5. Connecteur d'essai `test_auth` : son
  moyen `oauth2_client_credentials` déclare `app_id` (cas `me_get.application`, formulaire et
  `Basic` vérifiés) ; paquet refusé `tests/fixtures/packages_refused/jeton_champ_secret`.
* **Suppression d'une application** (`Connections::delete_app`, route
  `DELETE /api/v1/connect/apps/{id}`) : droit de l'appelant vérifié (`fn::connect_app_get`),
  application **fermée aux nouveaux usages avant toute destruction** (lot C7 ter : les deux
  fonctions de destruction passent l'application à `disabled` par `fn::connect_app_close`, dans
  l'écriture même où elles contrôlent qu'aucune connexion non supprimée ne s'en sert ; voir
  « Fermeture d'une application avant la destruction de ses secrets »),
  clé de signature détruite si elle est rangée, puis **secret client détruit**
  (`fn::connect_app_secret_destroy`, session système : `CONNECT_APP_IN_USE` tant qu'une
  connexion non supprimée se sert de l'application ; destruction immédiate de la fiche au
  `secret_path` par `fn::secrets_consumer_secret_destroy` de `lyxal_secrets`), puis application
  supprimée au nom de l'appelant (`fn::connect_app_delete`, qui rend `{ app }` : **aucun chemin
  de secret n'est rendu**). Un refus du coffre-fort arrête la suppression
  (`CONNECT_SECRET_UNAVAILABLE`, avec la cause) ; elle se rejoue. Une application sans secret
  rangé se supprime comme avant. Une fiche qui n'est pas celle du seul consommateur
  `lyxal_connect` en visibilité `restricted` (autre consommateur, fiche `revealable`, sorte
  `managed_token`) n'est **jamais détruite** : elle est laissée en place et la suppression
  continue — la fiche du secret client se crée donc avec `visibility: "restricted"`
  (`apps/lyxal-server/docs/PRODUCTION-CHECKLIST.md`). Application propre à une connexion :
  supprimée avec sa connexion, comme avant.
* **Générateur** (`scripts/connect/generate.py`) : `token_params` et `request_signature`
  s'écrivent dans `[auth] entries` ; un moyen `oauth2_client_credentials` à `token_params` est
  rejoué en connexion d'application (demande de jeton servie par le cas, champs cherchés dans
  son formulaire) ; un moyen qui déclare `request_signature` donne à chaque cas la clé
  `signature { key_id, headers }`, vérifiée au rejeu par la clé publique d'essai.
* **Essais** : `tests/connectors/fintecture.test.surql`, rejeu `recorded_cases_lot_cm3` (17 cas
  signés, demande de jeton avec `app_id`), `tests/authentifications.test.surql` (forme de
  `token_params`, destruction du secret client sous identités), `tests/it/signed.rs`,
  `connect_http` de `lyxal-server` (fiche du secret client absente après le `DELETE`).
* **Non fait dans ce lot** (ROADMAP, « Compléments de CM3 ») : webhooks (déchiffrement RSA par la clé privée :
  besoin `lyxal_crypto` signalé au CTO, rien n'est écrit), virement sortant (portée `payout`),
  clients, mandats électroniques, ressources `/res/v1`, AIS, administration OAC.

## Membre rendu d'une union GraphQL (lot F2)

Plan §17.9, §17.12 (PR F2) et §17.21. Un format déclaré de plus, contrôlé partout où un paquet
l'est (`ConnectorPackage`, `fn::connect_declared_response`, générateur, `CONNECTORS.md` §5 et
§5.1), et le connecteur `swan` repris avec lui. Aucune primitive ajoutée à `lyxal_crypto` ni au
Core ; `lyxal_outbound` n'est pas touché ; aucune table, aucun champ, aucun code d'erreur, aucune
fonction publique SurrealQL nouvelle. Aucun compte créé, aucun appel réel.

* **`errors.rejection`** (style `graphql_errors`, mutation seulement) :
  `{ "pointer": "/data/<champ>", "success": ["<TypeDeSuccès>", …] }`. Dans une réponse `2xx`
  sans `errors`, un `__typename` rendu au pointeur qui n'est pas un type de succès est un refus
  du service : `CONNECT_REMOTE_REJECTED`, jamais repris, `details: { status, provider_code }`
  où `provider_code` est **le nom du type de rejet** (`AccountNotFoundRejection`). Le libellé
  d'un rejet n'est ni demandé par le document, ni lu, ni rendu : il peut porter des données
  personnelles. Sans `__typename` lisible au pointeur, la sortie décide comme avant
  (`CONNECT_RESPONSE_INVALID` pour un pointeur sans valeur). Un succès sort comme avant.
* **Contrôle du paquet** (`ConnectorPackage`, règle `declaration`) : style `graphql_errors`,
  effet `write`, document qui sélectionne `__typename`, pointeur sous `/data/`, 1 à 16 noms de
  types GraphQL distincts ; clé inconnue de `rejection` refusée à la lecture.
* **Générateur** (chaîne G2, réglages `[graphql] union_results` et `rejections` inchangés) :
  une mutation dont l'union réunit des succès et des rejets déclare `errors.rejection` ; son
  document ne change pas (`__typename` et membres de succès). Une mutation sans champ de succès
  unique rend le membre de succès entier au lieu d'être à exclure ; ses rejets ne sont plus
  sélectionnés. Aucun réglage nouveau, aucun réglage retiré (`[graphql.results]` choisit
  toujours le champ rendu d'un succès à plusieurs champs).
* **`swan` régénéré** (version `0.1.1`, schéma inchangé) : 105 mutations déclarent
  `errors.rejection` (104 documents inchangés, sortie inchangée) ; `update_account_settings`
  ajoutée (deux succès sans champ commun : membre rendu entier, écriture sensible) : 166
  opérations, 49 exclues. `verifyBeneficiary` reste exclue (en développement ; son succès rend
  un jeton). Déclencheur `events` écrit à la main : webhook saisi, secret partagé choisi dans
  Swan (36 caractères au plus, UUID conseillé par Swan) et saisi à la création du point
  d'arrivée, vérifié en `shared_token` sur l'en-tête `x-swan-secret` ; événements dédoublonnés
  par `/eventId`, type lu dans `/eventType`. Aucune opération ne rend ni ne reçoit ce secret
  (création et modification d'un abonnement par l'API toujours exclues).
* **Essais** : `tests/declarees.test.surql` (membre rendu : succès, rejet, nom hors forme,
  résultat sans type, erreurs GraphQL et statuts HTTP d'abord), `tests/connectors/swan.test.surql`,
  `src/package/tests.rs` (refus du contrôle), opération `product_archive` du connecteur d'essai
  `test_shop` avec un cas de succès et un cas de rejet, paquet refusé
  `tests/fixtures/packages_refused/rejet_sans_type`, essais `UnionResults` de
  `scripts/connect/tests/test_graphql.py`, cas de `swan` écrits à la main
  (`close_account.rejection`, `initiate_credit_transfers.rejection`,
  `update_account_settings.pending` et `.rejection`, `refund.null`) ; un cas d'erreur peut
  porter `provider_code`, comparé au rejeu (`tests/it/execute.rs`).
* **À confirmer aux essais réels** : `__typename` des rejets rendus par Swan (noms du schéma) ;
  en-tête `x-swan-secret` et champs `eventId` et `eventType` des charges des webhooks de Swan.

Décisions prises au lot F2, absentes du plan (validées par le CTO le 2026-12-23 (délégation)) : plan §17.21.

## Formats hors authentification (lot F1)

Plan §17.9, §17.12 (PR F1) et §17.20. Cinq formats déclarés de plus, contrôlés partout où un
paquet l'est (`ConnectorPackage`, `fn::connect_declared_request` et `_response`,
`fn::connect_definition_check`, générateur, `CONNECTORS.md`), et cinq connecteurs repris avec
eux. Aucune primitive ajoutée à `lyxal_crypto` ni au Core ; `lyxal_outbound` n'est pas touché ;
aucune table, aucun code d'erreur nouveau. Aucun compte créé, aucun appel réel.

| Format | Déclaration | Effet |
| :--- | :--- | :--- |
| **Vérification Svix** (`CONNECTORS.md` §14) | vérification `hmac` : `content: "id.timestamp.body"` avec `id_header` et `timestamp_header` ; `secret_encoding: "base64"` et `secret_prefix` (`whsec_`) ; `list: { form: "versioned", signature: "v1" }` | contenu signé `identifiant.horodatage.corps` ; clé = secret saisi sans son préfixe, décodé de Base64, importée par `ExternalHmacKey` (HMAC-SHA256 de `lyxal_crypto`, inchangé) ; en-tête = entrées `v1,<signature>` séparées par des espaces, une seule suffit ; horodatage à 5 minutes ; un secret saisi qui ne se décode pas est refusé à la création et à la rotation (`CONNECT_INVALID_PARAMETERS`) |
| **Pagination par total** (§5) | `pagination.total` (pointeur) sur `page_number` et `offset_limit` | suite tant que les éléments lus restent sous le total rendu ; avec `page_number`, la taille de la page doit être connue (nombre, ou entrée obligatoire ou à valeur par défaut) ; total absent : fin |
| **Fin par page vide** (§5) | `pagination.stop_on_empty: true` sur `cursor_param` et `page_token` | un jeton rendu avec une page vide n'annonce aucune suite |
| **Refus rendu dans un succès** (§5) | `errors: { style: "success_code", code, success }` | dans une réponse 2xx, une valeur au pointeur `code` différente de `success` est un refus `CONNECT_REMOTE_REJECTED` avec ce code en `provider_code` (jamais le libellé) ; valeur absente : succès ; hors 2xx, statuts HTTP |
| **Page suivante en adresse relative** (§5) | style `next_url` (ou `link_header`) inchangé | un chemin absolu (`/v3/…?after=…`) est rendu tel quel à l'appelant, puis rendu complet par Rust sur l'adresse de base de l'opération (`src/request.rs`, `src/client.rs`) : même origine exigée, hôtes déclarés contrôlés comme pour toute requête ; un mot nu (`null`) ou la même adresse que la page lue n'annonce aucune suite |

* **PayFit** : déclencheur `events` (`webhook_manual`, secret `whsec_…` saisi, événements
  dédoublonnés par `svix-id`). Forme des charges non documentée publiquement : aucun type
  d'événement n'est lu.
* **HelloAsso** : déclencheur `notifications` (`webhook_manual`, `x-ha-signature` = HMAC-SHA256
  hexadécimal du corps, clé de signature du partenaire saisie, type lu dans `/eventType`) ; les
  trois listes à jeton seul (formulaires et associations de l'annuaire, associations d'un
  partenaire) suivent `continuationToken` jusqu'à la page vide et rendent leurs éléments sous
  une clé.
* **Spendesk** : treize listes de la version 1 par pages jusqu'à `meta.pagination.total`
  (30 par page par défaut) et le plan comptable par décalage jusqu'à `totalResults` ; sortie
  sous une clé. `wallet_load_list` ne rend pas de total : sans pagination. Description relue le
  2026-12-23 (empreinte nouvelle notée dans `coverage.md`).
* **Chorus Pro** : les 22 fonctions de réponse et leur aide sont remplacées par
  `errors: { style: "success_code", code: "/codeRetour", success: 0 }` ; `functions/` supprimé.
  Contenus de fichier en Base64 (`fichier_facture` du dépôt d'un PDF, `fichier_flux` du dépôt
  d'un flux) bornés à 4 000 000 de caractères (un fichier de 3 000 000 d'octets, sous la limite
  de 4 Mio du corps d'une requête, `MAX_BODY_BYTES`) et contrôlés par la règle `base64` du Core,
  au lieu de la limite par défaut des textes (4 096) : réglage `[inputs] base64_content` du
  générateur.
* **Bridge** : les douze fonctions de réponse des listes sont remplacées par le style `next_url`
  déclaré (`/pagination/next_uri`, sortie `/resources` sous une clé, erreurs sur
  `/errors/0/code`) ; `functions/` supprimé.
* **Générateur** : `total` et `stop_on_empty` de `[pagination.operations]`, style
  `success_code` de `[errors]`, `[inputs] base64_content` ; réglage `[functions] response`
  **retiré** (plus aucun connecteur ne l'utilise) ; essais `LotF1` de
  `scripts/connect/tests/test_generate.py`.
* **Essais** : connecteur d'essai `test_openapi` (cinq listes : total par pages et par
  décalage, page vide, adresse relative, refus dans un succès ; cas `.fin`, `.suite` et
  `.refus` écrits à la main), déclencheur `svix` de `test_echo` (vecteur public de la
  documentation de Svix dans `src/webhook/verify/tests.rs`), paquet refusé
  `tests/fixtures/packages_refused/total_sans_taille`, `tests/declarees.test.surql`,
  `tests/webhooks_secret.test.surql`, `tests/connectors/{payfit,helloasso,spendesk,chorus_pro,bridge}.test.surql`,
  cas `chorus_pro/invoice_pdf_deposit.grand.json` (contenu de 40 820 caractères).
* **À confirmer aux essais réels** : Svix — en-têtes `svix-*` réellement posés par PayFit (et
  non `webhook-*` de la convention « Standard Webhooks »), forme des charges ; HelloAsso —
  page vide en fin de liste de l'annuaire ; Spendesk — total rendu sur chaque page, taille par
  défaut ; Chorus Pro — `codeRetour` absent des réponses de dépôt, taille réellement admise
  d'un fichier ; Bridge — forme de `next_uri` sur la dernière page.

Décisions prises au lot F1, absentes du plan (validées par le CTO le 2026-12-23 (délégation)) : plan §17.20.

## Connecteurs Chorus Pro et Bridge (lot CM2)

Plan §17.12 (PR CM2) et §17.19. Deux connecteurs que le lot M2 débloque, enregistrés par la
release (`CHORUS_PRO`, `BRIDGE` de `RELEASE_CONNECTORS`) ; aucun compte créé, aucun appel réel :
tout ce qui suit vient des documentations publiques et reste à confirmer aux essais réels. Aucune
table, aucun code d'erreur, aucune fonction publique SurrealQL nouvelle ; `lyxal_crypto` et
`lyxal_outbound` ne sont pas touchés. Les deux connecteurs sont entièrement déclarés depuis le
lot F1 (aucune fonction propre).

| Connecteur | Source | Opérations | Authentification |
| :--- | :--- | :--- | :--- |
| `chorus_pro` | Description Swagger 2.0 de l'API « Factures » de Chorus Pro (AIFE), copie publique du dépôt `betagouv/api_gouv_swaggers` (sans licence : **non recopiée**, `[source] download` et empreinte) ; adresses de PISTE et forme de `cpro-account` recoupées avec le module public `account_fr_chorus` de Tryton | 22 générées dans 2 services, aucune exclue | `oauth2_client_credentials` (application PISTE, `client_secret_post`, portée `openid`) **et** en-tête joint `cpro-account` = Base64 de `{login}:{password}` du compte technique (`parts`, `encoding: "base64"`) |
| `bridge` | 43 blocs OpenAPI 3.1 des pages de la référence publique (`docs.bridgeapi.io/reference`, version `2025-01-15`, licence « Proprietary » : **non recopiés**, empreinte notée) | 37 générées dans 13 services, 4 exclues | `session` : en-têtes `Client-Id` et `Client-Secret` joints au jeton d'un utilisateur rendu par `POST /v3/aggregation/authorization/token` (`{ user_uuid }`, jeton de 2 heures) ; `composite_key` : les deux en-têtes seuls, pour les opérations de l'application |

* **Chorus Pro** (`connectors/chorus_pro/`, catégorie `accounting`) : factures émises (recherche, à traiter, consultation), factures reçues
  (recherche, à traiter, consultation, traitement), factures à valider (recherche,
  consultation, statuts visibles, correction, traitement), historique, téléchargement d'un
  groupe de factures, dépôt d'un flux, dépôt d'un PDF, soumission, complément, recyclage,
  demandes de paiement (recherche, traitement d'un rejet). Adresse de base
  `https://{environment}.piste.gouv.fr/cpro/factures` et point de jeton
  `https://{oauth_environment}.piste.gouv.fr/api/oauth/token` : deux étiquettes d'adresse de
  source `config`, de liste fermée (`api` ou `sandbox-api` ; `oauth` ou `sandbox-oauth`),
  fixées à la création de la connexion. Toutes les opérations sont des `POST` à corps JSON ;
  les douze recherches et consultations sont des **lectures** (`[effects]`) ; le téléchargement
  reste une écriture (il marque les factures comme téléchargées par le destinataire). L'en-tête
  `cpro-account` n'est jamais une entrée (`[inputs] headers_omitted`) : il est composé par
  Rust depuis les parties rangées dans `lyxal_secrets` et posé en en-tête sensible, jamais sur
  la demande de jeton. **Refus rendu dans un succès** : le
  service rend ses refus dans une réponse `200` dont `codeRetour` n'est pas 0 — style d'erreur
  déclaré `success_code` (lot F1), traduit en `CONNECT_REMOTE_REJECTED` avec le code en
  `provider_code`, jamais le libellé ; le corps d'un succès est rendu entier (liste,
  `parametresRetour` : page courante, pages, total). Contenus de fichier en Base64
  (`fichier_facture`, `fichier_flux`) de 4 000 000 de caractères au plus. Les
  recherches sont paginées par leurs entrées (`pageResultatDemandee`, `nbResultatsParPage` de
  l'objet de recherche) : aucune suite automatique. **Écritures sensibles** nommées
  (`[writes] sensitive`) : soumission, dépôt d'un flux (dépôts qui engagent), complément,
  recyclage, correction par le valideur, traitement d'une facture reçue ou à valider,
  traitement d'un rejet de demande de paiement. Essai de connexion : `invoice_supplier_search`
  (recherche sans critère). Débit non déclaré (quotas de l'application dans PISTE).
* **Bridge** (`connectors/bridge/`, catégories `banking` et `payment`) : utilisateurs, sessions
  Connect et de gestion, connexions bancaires (`items`), comptes, transactions, catégories et
  indicateurs, titres, banques (`providers`), liens et demandes de paiement, consentements,
  compte de paiement (bénéficiaires, versements, remboursements), parcours « guidance »,
  applications d'un partenaire. Version de l'API fixée par l'en-tête littéral
  `Bridge-Version: 2025-01-15` (`[headers]`, et `login.headers` pour l'appel de connexion).
  L'identifiant de l'utilisateur dont le jeton est demandé est le champ de configuration
  `user_uuid` de la connexion (une connexion `session` par utilisateur Bridge). Treize
  opérations **réservées au moyen `session`** (`http.auth: "bearer"`, réglage
  `[auth.operations]`) : celles que la référence dit appelées avec le jeton d'un utilisateur
  (sessions, connexions bancaires, comptes, transactions, titres, indicateurs) ; une connexion
  `composite_key` les refuse localement, avant tout appel. Les autres sont ouvertes aux deux
  moyens. **Listes** `{ resources, pagination: { next_uri } }` : `next_uri` est une adresse
  **relative**, lue par le style déclaré `next_url` (lot F1) : rendue telle quelle à
  l'appelant, puis rendue complète par Rust sur `https://api.bridgeapi.io` (même origine
  exigée, hôtes déclarés contrôlés), ignorée si elle n'avance pas. Erreurs lues sur
  `/errors/0/code`. Débit déclaré d'une requête par seconde, rafale de 60 (chez Bridge : 3 000
  requêtes par 5 minutes par application, 60 par minute par utilisateur). **Exclues** : l'appel
  de connexion (tenu par le moyen `session`) et la pièce jointe d'une transaction (la réponse
  porte une adresse de téléchargement sans authentification). **Écritures sensibles** :
  paiements, versements, remboursements, suppressions, et, nommées, créations d'utilisateur,
  d'application, de session et de consentement. Courriels, noms, téléphones et IBAN des
  exemples remplacés par des valeurs fictives dans les cas (`[cases.replace]`, 17).
* **Générateur** (`scripts/connect/generate.py`, plan §17.19) :
  `[auth.operations]` (opération réservée aux connexions d'un moyen : `http.auth`), en-têtes
  joints attendus dans les cas (`session`, `oauth2_client_credentials` à parties, encodage
  Base64 compris), cas d'une connexion d'application à parties (`connection: "application"`,
  `credentials.parts`, demande de jeton `token` servie) ; essais `LotCM2` de
  `scripts/connect/tests/test_generate.py`.
* **Essais** : un cas enregistré par opération (28 cas pour `chorus_pro`, dont le refus par
  `codeRetour` et le dépôt d'un grand fichier écrits à la main ; 68 pour `bridge`, dont une liste en `composite_key` avec sa
  page suivante écrite à la main), rejoués par `recorded_cases_lot_cm2` (une connexion
  d'application y reçoit ses parties, la demande de jeton est servie et ne porte aucun en-tête
  joint) ; `tests/connectors/{chorus_pro,bridge}.test.surql` (données, opérations déclarées
  sous l'identité sans droits).
* **Non fait dans ce lot** : les autres API de Chorus Pro (Structures, Utilisateurs,
  Transverses, Engagements… : aucune description publique lisible par machine trouvée, portails
  PISTE et communauté Chorus Pro injoignables) ; jeton Bridge demandé par `external_user_id`
  (une seule forme de corps par moyen) ; webhooks de Bridge ; pièces jointes des transactions.
* **À confirmer aux essais réels** : Chorus Pro — chemin de production
  (`api.piste.gouv.fr/cpro/factures`), authentification du client au point de jeton (corps ou
  Basic), portée `openid`, recherche sans critère comme essai, codes `codeRetour` de refus,
  taille des fichiers (dépôt d'un PDF, téléchargement : réponses bornées à 4 Mio), quotas ;
  Bridge — opérations de l'application appelées par une connexion `session` (jeton en plus des
  identifiants), partage du débit entre connexions d'une même application, forme de `next_uri`
  sur la dernière page, durée réelle du jeton (`expires_at`).

Décisions prises au lot CM2, absentes du plan (validées par le CTO le 2026-12-23 (délégation)) : plan §17.19.

## Connecteurs Evoliz, Alma et INPI RNE (lot CM1)

Plan §17.12 (PR CM1) et §17.17. Trois connecteurs que le lot M1 débloque, enregistrés par la
release (`EVOLIZ`, `ALMA`, `INPI_RNE` de `RELEASE_CONNECTORS`) ; aucun compte créé, aucun appel
réel : tout ce qui suit vient des documentations publiques et reste à confirmer aux essais réels.
Aucun format de paquet, aucune table, aucun code d'erreur, aucune fonction publique SurrealQL
nouvelle ; `lyxal_crypto` n'est pas touché.

| Connecteur | Source | Opérations | Authentification |
| :--- | :--- | :--- | :--- |
| `evoliz` | Description OpenAPI 3.0 publique d'Evoliz (`https://www.evoliz.io/api-docs/api-docs.yaml`, version 1.63, sans licence : **non recopiée**, `[source] download` et empreinte) | 226 générées dans 28 services, 10 exclues | `session` : clé publique et clé secrète → `POST /api/login` (JSON) → `access_token` et `expires_at`, jeton de 20 minutes (`ttl_seconds` 1 200), déconnexion `DELETE /api/v1/token` |
| `alma` | 17 blocs OpenAPI 3.1 des pages de la référence publique (`docs.almapay.com/reference`, sans licence : **non recopiés**, empreinte notée) | 16 générées dans 3 services, 1 exclue | `bearer` à gabarit `Alma-Auth {token}` (clé d'API) |
| `inpi_rne` | Documentations techniques PDF publiques de l'INPI (« API formalités » 3.0, « API Actes » 3.0, « API comptes annuels » 4 ; non recopiées) : paquet **écrit à la main** | 14, toutes en lecture, dans 3 services | `session` : identifiant et mot de passe → `POST /api/sso/login` (JSON) → `token` ; durée non documentée (`ttl_seconds` 3 600), aucune déconnexion documentée |

* **Evoliz** (`connectors/evoliz/`, catégorie `accounting`) : clients, prospects, fournisseurs,
  articles, devis, commandes, bons de livraison, factures, avoirs, acomptes, paiements, achats,
  banque, caisses, journaux comptables (dont le FEC), rapports, référentiels, facturation
  électronique (adresses de routage, transmission à la plateforme agréée, boîte de réception).
  Listes `{ data, links, meta }` : page suivante par l'adresse complète `links.next`
  (`next_url`, écrit par opération pour 52 listes ; le paramètre `page` n'est pas déclaré par la
  description) ; erreurs `{ error, message }` (`json_pointer` sur `/error`) ; débit déclaré d'une
  requête par seconde, rafale de 20 (100 requêtes par minute chez Evoliz). **Exclues** : appel de
  connexion et révocation du jeton (tenus par le moyen `session`), création d'une clé d'API
  (la réponse rend une clé secrète), liaison MyUnisoft (l'entrée porte la clé d'API d'un tiers),
  envois de fichier en `multipart/form-data` et une opération dépréciée (liste : `coverage.md`).
  **Écritures sensibles** nommées (`[writes] sensitive`) en plus des suppressions : paiements,
  avoirs créés depuis un document, enregistrement définitif d'une facture ou d'un avoir, envois
  par courriel, transmissions et refus à la plateforme agréée, création d'une entreprise,
  utilisateurs, abonnement. Téléphones admis en texte libre (`[inputs] plain`) ; deux motifs de
  la description réécrits (anticipations refusées par SurrealDB pour le gabarit des comptes
  clients, délimiteurs PHP pour le chemin d'accès) ; noms, adresses et identifiants de partage
  des exemples remplacés par des valeurs fictives dans les cas (`[cases.replace]`).
* **Alma** (`connectors/alma/`, catégorie `payment`) : la description publique lisible par
  machine est **mince** — 17 blocs, la plupart sans schéma de réponse. Livré : paiements (créer,
  lire, lister, modifier, annuler, rembourser, encaisser, envoyer le lien par courriel ou SMS,
  commandes et expédition d'un paiement), vérification d'éligibilité (deux versions, `POST` en
  lecture), expédition d'une commande, mouvements du solde. Listes `{ data, has_more }` par
  `starting_after` (page « Format des données ») ; erreurs lues sur `/error_code`. Six
  corrections faites aux blocs à l'extraction, notées en tête de `generate.toml`. Exclue :
  `POST /v2/orders/{order_id}/status` (dépréciée selon sa page). Toutes les écritures sur un
  paiement sont sensibles. Non déclarés, faute de source : débit, webhooks
  (IPN), opérations hors de ces pages.
* **INPI RNE** (`connectors/inpi_rne/`, catégorie `public_data`) : `service_check` (essai),
  `company_list` (recherche paginée par `page`), `company_get` (état actuel ou à une date),
  `company_diff_list` et `company_diff_count` (entreprises modifiées entre deux dates),
  `company_attachment_list`, `acte_list`, `acte_get`, `acte_download`, `bilan_list`, `bilan_get`,
  `bilan_download`, `bilan_saisi_list`, `bilan_saisi_get`. Les quatre listes à curseur ont des
  fonctions propres (`functions/inpi_rne.surql`) : la suite est demandée par `searchAfter`, dont
  la valeur est rendue dans l'en-tête de réponse `pagination-search-after`, qu'aucun style
  déclaré ne lit ; une page vide ou un curseur qui n'avance pas arrête la suite. SIREN contrôlés
  par la règle `siren` du Core, dates `AAAA-MM-JJ`, identifiants d'actes et de comptes bornés.
  Erreurs par statut (`429` : quotas journaliers de l'INPI). Aucune écriture, aucun dépôt de
  formalité ; accès SFTP non déclaré.
* **Générateur** (`scripts/connect/generate.py`, plan §17.16 point 14) : l'en-tête attendu d'un
  cas suit `token_template` ; un moyen `session` est rejouable (`[cases] auth = "session"`) :
  chaque cas porte `credentials.parts` (valeurs fictives) et l'appel de connexion (`login` :
  requête attendue composée depuis le gabarit du corps et `[cases] config`, réponse servie avec
  le jeton au pointeur déclaré, `expires_in` ou `expires_at` = `{window_end}`) ; essais
  `LotCM1` de `scripts/connect/tests/test_generate.py`.
* **Essais** : un cas enregistré par opération (282 cas pour `evoliz`, 22 pour `alma`, 21 écrits
  à la main pour `inpi_rne`), rejoués par `recorded_cases_lot_cm1` ;
  `tests/connectors/{evoliz,alma,inpi_rne}.test.surql` (données, opérations déclarées, fonctions
  propres de l'INPI sous l'identité sans droits).
* **À confirmer aux essais réels** : forme réelle des réponses de connexion (Evoliz, INPI),
  durée du jeton de l'INPI, effet d'une seconde connexion, `links.next` d'Evoliz sur la dernière
  page, six lectures d'Evoliz rendues sans pagination par la description, formes mêlées
  (`oneOf`) des entrées d'Evoliz contrôlées par leur type seul, réponses d'Alma (non décrites),
  noms `dateFrom` / `dateTo` des listes d'actes et de comptes de l'INPI (les exemples des PDF
  emploient aussi `from` / `to`), filtres admis par `companies/diff/count`.

Décisions prises au lot CM1, absentes du plan (validées par le CTO le 2026-12-22 (délégation)) : plan §17.17.

## Décisions prises au lot M1, absentes du plan (validées par le CTO le 2026-12-22, délégation)

| Point | Décision |
| :--- | :--- |
| Déconnexion | Le jeton de session ne vit que dans la mémoire de l'exécuteur : `Connections` reçoit le `ConnectClient` du nœud (`with_client`, branché par `lyxal-server`) ; seul un nœud qui garde un jeton appelle `logout`, sinon rien n'est envoyé. Faite à la révocation comme à la suppression (même place que la révocation OAuth), le plan ne nommant que la suppression |
| `fn::connect_definition_auth` | Sorte `session` acceptée (liste `kind` du Core étendue) pour rendre à l'hôte le moyen et ses hôtes à la déconnexion ; extension d'un contrat existant, pas de fonction nouvelle |
| `fn::connect_connection_write_allowed` | Inchangée : la garde ne nomme aucun moyen à parties, le plan annonçait une mise à jour qui n'a pas d'objet |
| Codes réutilisés | `CONNECT_REMOTE_UNAVAILABLE` pour un appel de connexion en `5xx` ou en panne de réseau, `CONNECT_REMOTE_REJECTED` pour une déconnexion refusée (journalisée, jamais bloquante), `CONNECT_OAUTH_URLS_REQUIRED` pour un moyen `session` sans `login` : le plan ne les citait pas |
| Gardes | Verrou par connexion et recul après un refus appliqués au moyen `session` seulement ; le plan les disait « utiles aussi aux moyens existants », qui ne sont pas modifiés |
| Recul | Déclenché par tout refus du fournisseur qui n'est ni un `429` ni un `5xx` (`400`, `401`, `403`, `404`, `422`…) ; par nœud, en mémoire, oublié au redémarrage |
| Marge | Une minute, ou la moitié de la durée pour un jeton de moins de deux minutes ; durée lue plafonnée par `ttl_seconds`, durée nulle ou négative lue comme absente |
| `login.headers` | `{ name, template }` sans `encoding` : l'encodage Base64 d'un en-tête composé est l'objet de M2 ; `content-type` et `accept` fixés par Rust |
| Étiquettes d'adresse | `login.url` et `logout.url` : source `config` seulement (ni application ni réponse d'un point de jeton pour ce moyen) |
| `config.<champ>` | Lit la configuration de la connexion, puis les valeurs des étiquettes d'adresse de source `config` (retirées de `config` à la création et gardées dans `address`) |
| Corps de connexion | Littéral `{ "$value": x }` pour un texte qui commencerait par `secret.` ou `config.` ; 32 feuilles et 6 niveaux au plus ; pas de liste ni de valeur nulle dans un formulaire |
| `expires_at` | Date RFC 3339 en UTC ou avec décalage `±HH:MM`, ou secondes Unix (nombre ou texte) |
| Valeurs saisies | `StaticCredentials::check_values(moyen)` remplace `check_header_values` : pour `session`, valeur non vide, 4 Kio au plus, sans caractère de contrôle, caractères non ASCII permis (un mot de passe part dans un corps, pas dans un en-tête) |
| Cas enregistrés | Champs `credentials.parts` et `login` du format des cas (`tests/it/execute.rs`) : connexion neuve et appel de connexion rejoué à chaque cas `session` |

## Chaîne de génération (PR G1, PR G2, PR G3)

`scripts/connect/generate.py` (guide : `CONNECTORS.md` §11) écrit le paquet d'un connecteur depuis
sa spécification OpenAPI 3.0 / 3.1 (JSON, ou YAML avec PyYAML) ou Swagger 2.0 et ses réglages
`connectors/<id>/generate.toml` : services complets, entrées en règles de `lyxal_core`, noms
stables (table `[names]`), effet, `idempotency_header`, pagination et erreurs parmi les styles
existants, cas enregistrés (requête attendue calculée à part, un `404` et un `429` par service),
rapport `coverage.md` (opérations couvertes et exclues, écarts depuis la génération précédente,
points à relire). Aucun SurrealQL, aucune table, aucune fonction publique n'a changé ; côté Rust,
`GENERATION_FILES` (`src/package/generation.rs`) écarte `generate.toml` et `coverage.md` de la
liasse embarquée, de l'empreinte et de `lyxal-connect-check`, et `tests/it/execute.rs` rejoue
plusieurs cas par opération (`<opération>.<cas>.json`, nombre de requêtes `requests`). Preuve :
le connecteur d'essai `test_openapi`.

**PR G2** : trois entrées de plus, ramenées à la même chaîne (réglages, rapport, noms stables,
cas rejoués, régénération avec écarts et versions, contrôle par `check_connectors.py`) :

* **GraphQL** (schéma SDL `.graphql`, `.graphqls`, `.gql`, ou résultat d'introspection JSON) : une
  opération par requête et mutation racine, document minimal (champs scalaires et identifiants des
  objets liés, profondeur 2) à relire, corps `graphql`, pagination `graphql_cursor` des connexions,
  erreurs `graphql_errors` (`user_errors` des mutations) ; réglages `[graphql]` (`path`, `title`,
  `version`). Preuve : `test_graphql` (hôte `api.vitrine.lyxal.test`).
* **Google Discovery** (`discovery#restDescription`) : ressources et méthodes, paramètres de chemin
  et de requête, schémas, portées, pagination `page_token`, erreurs `google`. Preuve :
  `test_discovery` (hôte `api.agenda.lyxal.test`).
* **Dropbox Stone** (fichier `.stone` ou répertoire de fichiers `.stone`) : espaces de noms,
  alias, structures, unions, routes RPC en `POST`, portées, suite `…/continue` en pagination
  `continue_operation`, erreurs sur `/error/.tag` ; réglages `[stone]` (`title`, `version`).
  Preuve : `test_stone` (hôte `api.coffre.lyxal.test`).

Essais du générateur : `scripts/connect/tests/test_generate.py`, `test_graphql.py`,
`test_discovery.py`, `test_stone.py`. Aucun SurrealQL, aucune table, aucune fonction publique n'a
changé ; côté Rust, trois paquets d'essai (`TEST_GRAPHQL`, `TEST_DISCOVERY`, `TEST_STONE`, non
publiés par la release) dont les cas sont rejoués par `tests/it/execute.rs`.

**PR G3** : outillage de suivi (guide : `CONNECTORS.md` §11.1), hors exécution, sans réseau dans
la CI :

* `scripts/connect/coverage.py` : tableau de bord du catalogue (Markdown, ou JSON par `--json`) :
  par connecteur, version, spécification lue (titre, entrée, version, empreinte), opérations
  déclarées, générées, gardées et exclues, opérations rejouées par un cas, points à relire non
  cochés, écarts depuis la génération précédente ; totaux par entrée de spécification ; anomalies
  (rapport absent ou différent du paquet, empreinte non notée, opération générée sans cas).
* `scripts/connect/spec_watch.py` : relit la spécification de chaque connecteur généré
  (`[source] path`, ou `[source] download` par `--fetch` : HTTPS, délai, taille bornée,
  redirections vers le même hôte seulement), compare empreinte et version à celles de la dernière
  génération et, en cas de changement, rejoue la génération en mémoire pour dire les opérations
  ajoutées, retirées ou modifiées et la version qui en résulterait. À la main ou par une tâche
  planifiée hors production ; jamais par la CI.
* `scripts/connect/generate.py` note désormais l'empreinte de la spécification lue dans
  `coverage.md` (`spec_fingerprint`) ; les rapports des quatre connecteurs d'essai générés sont
  régénérés (une ligne de plus, paquets et versions inchangés).

Essais : `scripts/connect/tests/test_coverage.py`, `test_spec_watch.py` (CI `ci.yml`, job `test`,
et `scripts/ci/ci_local.sh`). Aucun SurrealQL, aucune table, aucune fonction publique, aucun
Rust n'a changé.

## Connecteur Stripe complet (PR V1-1)

Premier connecteur de la V1 porté sur la chaîne de génération (plan §8.1, ligne `stripe`) : le
paquet écrit à la main (services `core` et `billing`, six opérations) est remplacé par toute l'API
de Stripe, **générée** par `scripts/connect/generate.py` depuis `stripe/openapi`
(`openapi/spec3.json`, OpenAPI 3.0.0, version d'API `2026-09-30.endive`), relue (points de
`coverage.md` cochés), complétée par deux opérations écrites à la main (`keep` de
`generate.toml`). Version du paquet : `0.2.0` (rupture). Spécification sous licence MIT,
**recopiée** avec sa licence dans `specs/stripe/` (comme GitHub) : `generate.py --check` rejoue la
génération dans la CI sans réseau.

| Élément | Contenu |
| :--- | :--- |
| Opérations | 552 (550 générées, 2 à la main), 38 services (`accounts`, `balance`, `billing`, `billing_portal`, `charges`, `checkout`, `climate`, `coupons`, `credit_notes`, `customers`, `disputes`, `entitlements`, `events`, `files`, `financial_connections`, `forwarding`, `identity`, `invoices`, `issuing`, `payment_intents`, `payment_links`, `payment_methods`, `payment_records`, `payouts`, `products`, `quotes`, `radar`, `refunds`, `reporting`, `setup_intents`, `subscriptions`, `tax`, `terminal`, `tokens`, `transfers`, `treasury`, `webhook_endpoints`, `apps`) choisis par préfixe du chemin (`[[services.prefix]]`) |
| Exclues (52, avec leur raison) | 44 aides de test `/v1/test_helpers/*` (plan §8.1) ; 6 dépréciées par la spécification (cartes et comptes bancaires d'un client par les anciens chemins, approbation et refus d'une autorisation Issuing) ; `POST /v1/files` et `GET /v1/quotes/{quote}/pdf` (hôte de contenu `files.stripe.com`, reportés) |
| Moyen | Clé secrète ou restreinte (Bearer) ; essai et « qui suis-je » : `account_whoami` |
| Requêtes | En-tête `Stripe-Version: 2026-09-30.endive` fixé (`[headers]`) ; corps des écritures en formulaire à crochets (encodeur `form_brackets`, `[body] form_encoder`) ; paramètres de requête `deepObject` dépliés (`created[gte]`, `expand[]` ; `[inputs] deep_object`) ; `Idempotency-Key` sur toutes les écritures (`[writes] idempotency_header`) |
| Pagination | Listes : `cursor_param` sur `starting_after` (dernier identifiant de `data`, tant que `has_more`), en avant seulement : curseur arrière `ending_before` non repris (`[inputs] query_omitted`) ; recherches (`*_search`, 7) : `cursor_param` sur `page` (`next_page`, tant que `has_more`) ; 4 listes sans pagination chez Stripe |
| Erreurs | Style `stripe` (`error.code`, sinon `error.type` ; paramètre refusé en `CONNECT_INPUT_INVALID` avec `param`) |
| Écritures sensibles | 94 notées dans `coverage.md` (suppressions, débits, remboursements, versements, virements, paiements, moyens de paiement) : Stripe n'a pas de portée OAuth par opération ; restriction par une clé restreinte côté Stripe |
| Déclencheurs | Inchangés : `events` (point d'arrivée `stripe_webhook_endpoint` créé par l'API, signature `Stripe-Signature`) et `events_polled` (`event_changes`) |
| Cas enregistrés | 638 (un par opération, un `404` et un `429` par service), rejoués par `tests/it/execute.rs` (`recorded_cases_stripe`) ; fonctions propres jouées par `tests/connectors/stripe.test.surql` |

Opérations écrites à la main (`connectors/stripe/functions/stripe.surql`) : `account_whoami`
(`GET /v1/account` ; compte extérieur = compte Stripe, libellé : nom affiché, sinon nom de
l'entreprise, sinon adresse ; pays) et `event_changes` (interrogation des événements, inchangée
depuis la PR A5) ; aide `fn::connect_op_stripe_v0_error`.

Générateur (`scripts/connect/generate.py`), changements de la PR V1-1, essayés par
`scripts/connect/tests/test_generate.py` :

* `[body] form_encoder = "form_brackets"` : corps de formulaire écrit `{ encoder: "form_brackets",
  value }`, objets et listes gardés ; requête attendue des cas aplatie à crochets (`body_form`) ;
* `[inputs] deep_object = true` : paramètre de requête `style: deepObject` déplié : membres
  simples d'un objet en `nom[membre]` (entrée `nom_membre`), liste de valeurs en `nom[]`, valeur
  simple en `nom` ;
* `[inputs] empty_strings = true` : texte vide accepté dans les champs facultatifs sans longueur
  minimale des corps d'écriture (règle `max_length` du Core seule ; `""` efface la valeur chez
  Stripe : description, adresse, `metadata[clé]`) ; jamais dans un champ exigé ni un élément de
  liste ;
* `[inputs] query_omitted` : paramètres de requête jamais repris comme entrées (`ending_before`) ;
* corps facultatif, objet fermé sans propriété (Stripe le déclare sur ses lectures et
  suppressions) : aucun corps (règle générale ; les autres connecteurs générés sont reproduits à
  l'identique).

Rust : encodeur `form_brackets` (`src/encoder.rs`, liste fermée `schemes::ENCODER`), dépendance
`form_urlencoded` (déjà dans l'arbre par `lyxal_outbound`). Aucun SurrealQL du module, aucune
table, aucune fonction publique n'a changé.

## Décisions prises en PR V1-1, absentes du plan (validées par le CTO le 2026-12-20, délégation)

| Point | Décision |
| :--- | :--- |
| Formulaires de Stripe | Encodeur Rust `form_brackets` ajouté à la liste fermée (objets et listes imbriqués à crochets), plutôt qu'un aplatissement en SurrealQL dans chaque opération : la forme du corps reste une valeur, l'encodage est fait une fois, borné, et la requête attendue des cas reste un formulaire |
| Paramètres `deepObject` | Dépliés par le générateur (`[inputs] deep_object`) en entrées simples ; un membre non simple d'un objet `deepObject` est noté et non repris |
| Corps vides des lectures | Corps facultatif, objet fermé sans propriété : aucun corps, pour tous les connecteurs générés (sans effet sur ceux qui existent) |
| Spécification | Recopiée dans `specs/stripe/` avec sa licence MIT (8,3 Mio), comme GitHub, pour une génération reproduite dans la CI sans réseau ; `[source] download` noté pour `spec_watch.py --fetch` |
| Version d'API | `Stripe-Version` fixé à la version de la spécification (`2026-09-30.endive`) sur les opérations générées ; les deux opérations écrites à la main ne l'envoient pas (version du compte), comme avant |
| Noms | `account_get` (essai et « qui suis-je ») renommé `account_whoami` (forme `<x>_whoami` des connecteurs générés) ; `account_get` est désormais l'opération générée `GET /v1/account` (compte entier) ; `customer_list`, `payment_intent_list`, `customer_create`, `invoice_create` gardent leur nom (générées) ; table `[names]` relue (recherches en `*_search`, réglages en `*_settings_get` / `_update`, `connected_account_get` pour `GET /v1/accounts/{account}`) |
| `invoice_create` | Opération générée : elle ne force plus `auto_advance` faux ni `collection_method` (l'appelant les choisit ; défaut de Stripe : finalisation automatique) |
| Texte vide | Accepté dans les champs facultatifs des écritures (`[inputs] empty_strings`), pour effacer une valeur comme le permet Stripe ; sans règle déduite du nom (une adresse effacée n'est pas une adresse) |
| Curseur arrière | `ending_before` retiré des entrées des listes (`[inputs] query_omitted`) : la suite des pages ne va qu'en avant, les deux curseurs ensemble seraient refusés |
| Idempotence | `Idempotency-Key` sur toutes les écritures, suppressions comprises (sans effet chez Stripe sur une suppression, sans risque) |
| Devises | Règle `currency_code` de `lyxal_core` (code ISO 4217 rendu en majuscules) ; Stripe documente des codes en minuscules : acceptation des majuscules **à vérifier aux essais réels** (sinon, réglage du générateur pour une règle en minuscules) |
| Moyens | Clé secrète ou restreinte (Bearer) seulement : Basic (clé en nom d'utilisateur) non gardé (même effet) ; OAuth de Stripe Connect hors du périmètre |
| Reportés | Envoi d'un fichier (`POST /v1/files`) et PDF d'un devis (`GET /v1/quotes/{quote}/pdf`) : hôte de contenu `files.stripe.com` ; à écrire à la main (encodeur `multipart_form_data`, sortie binaire) |
| Écritures sensibles | Notées dans `coverage.md`, sans portée distincte (Stripe n'en a pas) |

## Complétion des connecteurs de la V1, PR V1-2 : Slack

Le connecteur `slack` couvre la **Web API complète**, **générée** par `scripts/connect/generate.py`
(réglages `connectors/slack/generate.toml`, rapport `connectors/slack/coverage.md` hors du
paquet), relue (points de `coverage.md` cochés), en version `0.1.1`. Un cas enregistré par
opération (et un `404` et un `429` par service : 376 cas), rejoué par `tests/it/execute.rs`
(`recorded_cases_slack`, groupe propre) ; fonctions propres et opérations déclarées jouées par
`tests/connectors/slack.test.surql`.

| Point | Contenu |
| :--- | :--- |
| Spécification | Description OpenAPI 3.0.3 **construite** à partir des fiches Markdown des 384 méthodes de la documentation actuelle (`docs.slack.dev/reference/methods/<méthode>.md` : méthode HTTP, arguments, portées des jetons de robot et d'utilisateur, palier de débit, méthodes dépréciées, exemples) et des exemples de réponse de `slackapi/slack-api-specs` (`web-api/slack_web_openapi_v2.json` 1.7.0, MIT) quand la documentation n'en donne pas. Ni l'une ni l'autre n'est recopiée (documentation sans licence) : empreinte notée dans `coverage.md`, régénération par `--spec` (`check_connectors.py` : « génération non rejouée ») |
| Opérations | 304 dans 35 services (303 générées, `auth_test` gardée à la main) ; 81 méthodes exclues avec leur raison (`[exclude]`) ; 193 écritures |
| Services | Famille de la méthode (`chat`, `conversations`, `users`, `files`, `reactions`, `pins`, `bookmarks`, `usergroups`, `views`, `team`, `search`, `canvases`, `slack_lists`, `calls`, `dnd`, `assistant`, `slackbot`, `workflows`, `todos`, `auth`) ; `admin.*` découpé par sous-famille (`admin_users`, `admin_conversations`, `admin_teams`… 15 services) ; petites familles regroupées (`api`, `apps`, `openid` → `auth` ; `bots`, `migration` → `users` ; `dialog` → `views` ; `blocks`, `entity` → `chat` ; `emoji` → `team` ; `agents` → `assistant`) |
| Requêtes | Méthode HTTP de la documentation : `GET` en paramètres de requête ; `POST` toujours en **formulaire** (`application/x-www-form-urlencoded`, accepté par toutes les méthodes) ; listes et objets (blocs, pièces jointes, vues, métadonnées) passés en texte (liste à virgules ou JSON encodé, comme le demande Slack), bornés à 100 000 caractères (`text` 40 000, `markdown_text` 12 000) ; argument `token` jamais repris |
| Pagination | `cursor_param` sur `cursor`, page suivante à `/response_metadata/next_cursor` (chaîne vide : fin) ; `files.list` en `page_number` (`page`, `count`), `search.messages` aussi, sous le total rendu ; 12 listes sans pagination (rendues entières par Slack) |
| Erreurs | Style déclaré `slack_ok` : `ok: false` en HTTP 200 lu comme une erreur (`ratelimited` → débit, repris pour une lecture ; `invalid_auth`, `token_revoked`… → identifiants refusés ; `missing_scope` → portée manquante) ; aide `fn::connect_op_slack_v0_error` gardée pour `auth_test` |
| Portées | Portées du jeton de robot, sinon celles du jeton d'utilisateur ; plusieurs portées d'une méthode lues comme des alternatives (`scopes_any` : `channels:read` ou `groups:read`…) : seules les portées communes sont exigées, les autres offertes à l'autorisation |
| Débit | Paliers de Slack (1 à 4 et « spécial ») notés par méthode dans la description construite ; débit déclaré de la connexion : 1 appel par seconde (limite de `chat.postMessage` par canal, la plus stricte des écritures courantes), `Retry-After` honoré |
| Moyens, essai, webhooks | Inchangés : OAuth 2.0 v2 (portées à virgules, sans PKCE, jeton de robot), jeton saisi (Bearer) ; `auth_test` (essai et « qui suis-je » : espace de travail) ; déclencheur `events` (webhook d'application, signature `v0`, défi `url_verification`, routage par `team_id`) |
| Envoi de fichiers | `files.upload` (retirée par Slack le 2025-11-12) remplacée par `files.getUploadURLExternal` puis `files.completeUploadExternal`, exclues au lot F4 : l'adresse de téléversement est un secret et l'envoi des octets n'est pas fait par le connecteur (chemin Rust à venir, `ROADMAP.md`) |

Libellés français des 303 opérations générées écrits un à un (`[labels_fr]`, glossaire
`scripts/connect/glossaire.toml`), libellés des 35 services en français et en anglais. Les
anciennes fonctions propres `chat_post_message` (requête et réponse) et `conversations_list`
(réponse) sont remplacées par les opérations déclarées : même nom, sortie désormais rendue telle
que Slack la donne (`conversations_list` : `{ channels }` sans projection ; `chat_post_message` :
réponse entière).

## Décisions prises en PR V1-2, absentes du plan (validées par le CTO le 2026-12-20, délégation)

| Point | Décision |
| :--- | :--- |
| Source | La documentation actuelle de Slack fait foi : `slack-api-specs` est figée (portées historiques, écritures déclarées en `GET`, argument `token`, méthodes retirées) et ne couvre que 174 méthodes ; 220 méthodes de la documentation y manquent. Description construite par un script hors du dépôt (non commis : lecture de pages sans licence) ; à commettre sous `scripts/connect/` si le CTO veut la régénération automatique |
| Méthodes retirées | Absentes de la documentation, donc non générées : `apps.permissions.*` (6), `oauth.token`, `workflows.stepCompleted`, `workflows.stepFailed`, `workflows.updateStep` ; `files.upload` (retirée le 2025-11-12) exclue |
| Rappels (`reminders.*`) | **Exclus**, contrairement au plan §8.1 : dépréciés par Slack en mars 2023 et sans effet aujourd'hui (fonction retirée du produit) ; de même `stars.*` (dépréciés en mars 2023) et `users.setActive` (sans effet) |
| Autres exclusions | Parcours OAuth et OpenID (`oauth.*`, `openid.connect.token` : faits par `lyxal_connect`), `auth.revoke` et `apps.uninstall` (révocation par la suppression de la connexion), `rtm.*` et `apps.connections.open` (WebSocket), méthodes du jeton de configuration (`apps.manifest.*`, `apps.collaborators.*`, `apps.icon.set`, gestion d'applications, `tooling.tokens.rotate`), plateforme Deno (`apps.datastore.*`, `apps.auth.external.*`, `functions.*`, permissions des déclencheurs de flux), méthodes en aperçu (`agents.conversations.*`, `apps.user.connection.*`), `admin.analytics.getFile` (fichier gzip), envois `multipart` (`admin.usergroups.uploadUsers`, `users.setPhoto`), permissions de types de déclencheurs (portée `client`) |
| Formulaire seulement | Tous les `POST` en formulaire, jamais en JSON : un seul format pour toutes les méthodes (le JSON n'est pas accepté par toutes) ; curseur de page passé en paramètre de requête aussi en `POST` (accepté par Slack ; à confirmer aux essais réels) |
| Effets | Lectures envoyées en `POST` marquées `read` (listes, `info`, `get*`, `lookup`, recherches ; 56 méthodes) ; écritures envoyées en `GET` par Slack marquées `write` (12 : `admin.emoji.*`, `users.deletePhoto`, `files.remote.share`, `conversations.declineSharedInvite`…) ; `files.getUploadURLExternal` reste une écriture |
| Jetons d'utilisateur | `search.*`, `admin.*` et quelques autres méthodes n'acceptent qu'un jeton d'utilisateur (`xoxp-`), avec des portées d'Enterprise pour `admin.*` : le parcours OAuth ne rend que le jeton de robot ; ces méthodes passent par une connexion à jeton saisi (Bearer). Jeton d'utilisateur par OAuth (`authed_user.access_token`) non fait |
| Écritures sensibles | Suppressions et retraits listés dans `coverage.md` (35) ; s'y ajoutent, à surveiller, les écritures d'administration sans « delete » dans le nom (`admin_users_deactivate`, `admin_users_set_owner`, `admin_users_session_reset`, `admin_users_session_invalidate`, `admin_conversations_bulk_archive`, `admin_teams_settings_*`). Désactivation par organisation : n'existe pas encore (même point que la PR B3) |
| Portée manquante | Le style `slack_ok` ne rend pas la liste `needed` que donnait l'ancienne fonction propre |
| Exemples | Argument obligatoire sans exemple dans la documentation : valeur fictive (`C0123456789`, `U0123456789`, `marie@example.com`…) ; argument sans type dont la valeur par défaut est un entier lu comme entier (`count`, `page`) ; chaînes à l'allure de jetons remplacées par `jeton-exemple` |
| Essais | Groupe de rejeu propre à Slack (`recorded_cases_slack`) pour garder chaque test sous quelques minutes |
| Version | `0.1.1` (opérations ajoutées et modifiées) |

## Connecteurs de la V1, PR V1-3 : Google complet

Le connecteur `google` est désormais **généré** par `scripts/connect/generate.py` depuis
55 documents Google Discovery réunis (chaîne G2 : Discovery → OpenAPI `x-lyxal-*` →
générateur), relu (points de `coverage.md` cochés après relecture) et complété par les
opérations écrites à la main de la V1, gardées telles quelles (`keep` de `generate.toml`,
fonctions `connectors/google/functions/google.surql`). Les documents Discovery ne portent aucune
licence : ils ne sont **pas recopiés** dans le dépôt (`[source] download` sur l'annuaire
`https://www.googleapis.com/discovery/v1/apis`, empreinte du répertoire notée dans
`coverage.md` ; régénération par `--spec <répertoire>`).

| Élément | Valeur |
| :--- | :--- |
| Services | 36 services de l'inventaire (`CATALOGUE_INVENTAIRE.md`, lignes « V1 (google) ») plus `account` : `admin`, `ads`, `analytics`, `analytics_admin`, `bigquery`, `books`, `business_profile`, `calendar`, `chat`, `classroom`, `contacts`, `docs`, `drive`, `forms`, `gemini`, `gmail`, `groups`, `keep`, `maps`, `meet`, `merchant`, `perspective`, `photos`, `play`, `search_console`, `sheets`, `slides`, `storage`, `tasks`, `translate`, `vertex_ai`, `vision`, `workspace_events`, `youtube`, `youtube_analytics` |
| Opérations | 1 762 : 1 748 générées, 14 écrites à la main ; 1 182 exclues avec leur raison (1 082 ressources de Vertex AI hors inférence, 50 de Cloud Identity hors groupes, 26 dépréciées, 5 téléversements à chemin `{+…}`, 5 `teamdrives` de Drive (remplacés par `drives`), 4 passerelles de Vertex AI, 1 méthode retirée par Google, 1 méthode d'essai de YouTube, 1 suppression d'événement d'Agenda déjà écrite à la main, 7 dont l'objet est un secret : lot F4) |
| Adresses | Adresse de base propre à chaque API (`http.base_url` de l'opération, nouveau), 43 hôtes déclarés (`hosts.exact`) |
| Moyens | OAuth 2.0 (PKCE S256, accès hors ligne, autorisation progressive) ; compte de service (`oauth2_jwt_bearer`, PR A3) ; clé d'API dans `x-goog-api-key` (nouveau : Maps, Traduction, Gemini, Perspective) |
| Portées | Une portée exigée par opération (portées de Discovery lues comme des alternatives : la première de `[discovery] scope_order`, sinon une portée de lecture pour une lecture, jamais `cloud-platform`) ; les autres offertes à l'autorisation (`offered_scopes`, 92) |
| Pagination, erreurs | `pageToken` / `nextPageToken` (`page_token`), style d'erreur `google` |
| Contenus | Variante `<nom>_upload` des méthodes qui reçoivent un contenu (`multipart_related`, `uploadType=multipart`), variante `<nom>_download` des méthodes qui rendent un contenu (`alt=media`, sortie binaire), export de Drive rendu directement ; 4 Mio au plus dans chaque sens |
| Libellés | Libellés français des 1 755 opérations générées écrits un à un (`[labels_fr]`, glossaire `scripts/connect/glossaire.toml`) ; description `lyxal_i18n` du connecteur mise à jour |
| Cas | Un cas enregistré par opération, plus un `404` et un `429` par service (1 839 fichiers), rejoués par `tests/it/execute.rs` (groupe propre `recorded_cases_google`, hôte reçu contrôlé) |
| Version | `0.1.2` (régime pré-production) |

Opérations écrites à la main gardées : `userinfo` (essai, « qui suis-je ») ; Agenda :
`calendar_event_list`, `_create`, `_update`, `_delete`, `calendar_freebusy`,
`calendar_event_changes` ; Drive : `drive_file_list`, `drive_file_upload`, `drive_changes_list` ;
Gmail : `gmail_message_send`, `gmail_message_list`, `gmail_message_get`, `gmail_history_list`.
`drive_file_get`, déclarée à la main jusqu'ici, est remplacée par l'opération générée du même nom
(même entrée `file_id` ; masque des champs `fields` en entrée au lieu d'un masque fixe). Les
déclencheurs (`calendar_events` par canal `watch`, `gmail_messages`, `calendar_changes`,
`drive_changes` par interrogation) et le compte de service sont inchangés.

Changements du socle (Rust, SurrealQL) :

* **Adresse de base par opération** : `http.base_url` d'une opération déclarée (adresse HTTPS
  littérale sans étiquette, paramètre, fragment ni identifiants, d'un hôte déclaré : contrôlé par
  `ConnectorPackage` à la publication) recopiée par `fn::connect_declared_request` dans la
  description de requête ; `RequestDescription::parse` la refuse avec `url` ou hors HTTPS ;
  `ConnectClient` la joint aux segments à la place de l'adresse de base du connecteur, l'hôte
  restant contrôlé par `lyxal_outbound` (destination déclarée). Essais : `src/request.rs`,
  `src/package/tests.rs`, `tests/declarees.test.surql`.

Générateur (`scripts/connect/generate.py`), changements de la PR V1-3, essayés par
`scripts/connect/tests/test_discovery.py` (classe `MultiDocument`) :

* réunion d'un répertoire de documents Discovery (`merge_discovery`), chaque API gardant son hôte
  (`base_url` des opérations, hôtes ajoutés) ; `[discovery.apis.<fichier>]` : `name` (préfixe
  des noms), `only` et `only_reason` (ressources retenues), `name_skip` (ressources écartées des
  noms) ;
* `[discovery] scopes = "one"` et `scope_order` (une portée exigée, les autres offertes),
  `common_parameters` (paramètres communs repris en entrée : `fields`), `media` (variantes
  `_upload`, `_download` et contenu rendu directement ; portées `.metadata` écartées d'un
  téléchargement) ;
* `[inputs] max_depth` (niveaux d'objets décrits champ par champ, 1 à 4 ; 2 pour Google, dont le
  paquet dépasserait 16 Mio à 3 niveaux) ;
* objet dont toutes les propriétés sont en lecture seule (champs « Output only » de Google) :
  borné par sa taille sérialisée, jamais un schéma d'objet sans champ, refusé par `lyxal_core` à
  l'installation (`CORE_INVALID_ARGUMENT`) ; noté dans le rapport.

## Décisions prises en PR V1-3, absentes du plan (validées par le CTO le 2026-12-20, délégation)

| Point | Décision |
| :--- | :--- |
| Adresse de base par opération | Les API Google sont servies par 43 hôtes : `http.base_url` ajouté aux opérations déclarées (socle Rust et SurrealQL) plutôt qu'une adresse complète `url` (qui écarte `path` et `query`) ou un connecteur par API (le plan veut un connecteur `google`) |
| Segments composés | Identifiant suivi d'une action collée (`{name}:batchUpdate`, 248 opérations dans 25 services) : segment `{ "join": [...] }` de la déclaration, mis bout à bout par `fn::connect_declared_segment` et contrôlé par `ConnectorPackage` (2 à 4 parties, sans `/`) ; relevé par la revue de la PR (le paramètre restait littéral) |
| Générateur commun modifié | Changements nécessaires listés ci-dessus (réunion de documents, portées en alternatives, médias, `name_skip`, `max_depth`) ; aucun changement de comportement pour les autres connecteurs (`--check` rejoué) |
| Spécifications non recopiées | Aucune licence déclarée par les documents Discovery (conditions d'utilisation des API Google seulement) |
| Périmètre de Vertex AI | Ressources d'inférence seulement (modèles publiés, points de terminaison, contenus mis en cache, corpus RAG, travaux par lots et de réglage) ; 1 082 méthodes d'administration de la plateforme exclues (`only_reason`) ; passerelles `invoke` et `science` exclues |
| Périmètre de Groupes | Cloud Identity limité aux groupes et appartenances (`groups`), 50 méthodes d'appareils, de règles et de fournisseurs SSO exclues ; API d'administration de l'espace dans `admin` |
| Services de l'inventaire | Google+ : arrêté par Google, aucune API (ligne de l'inventaire sans opération) ; Google My Business : API Business Profile (`business_profile`, comme la ligne Google Business Profile) ; Google Workspace : ensemble des API de l'espace couvertes par leurs services, plus `workspace_events` ; Maps : seules Places et Address Validation sont décrites par Discovery (Routes, Geocoding hors Discovery, non faites) ; Photos : `sharedAlbums.get` retiré par Google le 2025-03-31, exclu |
| Exclusions | `teamdrives` de Drive (dépréciés, remplacés par `drives`), méthodes dépréciées, téléversements à chemin `{+…}` sans `flatPath`, méthode d'essai de YouTube, suppression d'un événement d'Agenda (doublon de `calendar_event_delete`) |
| Portées en alternatives | Une portée plus large acceptée par Google (`drive` au lieu de `drive.metadata.readonly`) suffit depuis le lot F6 (`scopes_any`) ; portée exigée choisie de la plus étroite à la plus large (`scope_order`), alignée sur les opérations écrites à la main |
| Portées sensibles et restreintes | Portées Gmail et Drive restreintes ou sensibles chez Google (vérification de l'application, audit de sécurité) : exigées opération par opération comme les autres ; écritures sensibles (suppressions) listées dans `coverage.md` ; désactivation par organisation non faite (comme en PR B3) |
| Clé d'API | Moyen `api_key_header` (`x-goog-api-key`) ajouté pour les API qui l'acceptent ; une opération qui exige OAuth refuse une connexion par clé chez Google |
| Google Ads | L'API exige l'en-tête `developer-token` (et `login-customer-id` pour un compte gestionnaire) : fournis depuis le lot F6 (« Corrections du lot F6 ») |
| Profondeur des entrées | `[inputs] max_depth = 2` : au-delà, objet contrôlé par sa taille sérialisée seulement (paquet de 27 Mio à 4 niveaux, 17,8 Mio à 3, environ 12 Mio à 2) |
| Opérations générées et écrites à la main | Agenda, Drive et Gmail : les opérations générées (Gmail sur `gmail.googleapis.com`) coexistent avec les opérations écrites à la main, gardées sous leurs noms ; noms générés qui entraient en collision renommés (`calendar_event_search`, `calendar_event_replace`, `drive_file_search`) ; `drive_file_get` remplacée par l'opération générée |
| Noms | Noms dérivés trompeurs corrigés dans `[names]` (pluriels mal tronqués, versions dans les noms, noms trop longs raccourcis) |
| Cas enregistrés | Hôte de la requête reçue contrôlé quand le cas le déclare (adresse de base propre à l'opération) ; groupe de rejeu propre à Google (taille) |
| Version | `0.1.2` (régénération sur la `0.1.0` de la V1, puis segments composés) |

## Connecteurs de la V1, PR V1-4 : Microsoft complet

Le connecteur `microsoft` est désormais **généré** par `scripts/connect/generate.py` depuis la
description OpenAPI de Microsoft Graph v1.0 publiée par Microsoft (`microsoftgraph/msgraph-metadata`,
`openapi/v1.0/openapi.yaml`, licence MIT), relu (points de `coverage.md` cochés après relecture)
et complété par les opérations écrites à la main de la V1, gardées telles quelles (elles ont des
fonctions propres : `connectors/microsoft/functions/microsoft.surql`). La description est
**recopiée compressée** (`specs/microsoft/openapi.yaml.gz`, 2,1 Mio pour 45 Mio de YAML) avec sa
licence (`specs/microsoft/LICENSE`) ; son empreinte est celle du contenu décompressé, égale à
celle du fichier publié.

| Élément | Valeur |
| :--- | :--- |
| Services | 29 services (plan §8.1) : `account`, `outlook`, `calendar`, `contacts`, `people`, `onedrive`, `excel`, `sharepoint`, `teams`, `chats`, `teamwork`, `communications`, `planner`, `todo`, `onenote`, `users`, `groups`, `directory`, `applications`, `identity`, `role_management`, `intune`, `devices`, `security`, `reports`, `bookings`, `education`, `subscriptions`, `search` |
| Opérations | 2 671 : 2 646 générées, 25 écrites à la main (dont 13 écritures d'extensions ouvertes : nom en entrée, données à la racine du corps) ; 15 597 des 18 243 opérations de la description exclues avec leur raison : 15 549 hors du périmètre retenu (`[scope]`, comptées par raison dans `coverage.md` : `$count`, conversions de type OData, fonctions à paramètres dans le chemin, chemins secondaires d'un utilisateur ou d'un groupe, navigations profondes, Entra ID Governance, fonctions de calcul d'Excel, analyses d'Intune, contenus bruts `$value`…), 23 dépréciées, 13 à corps binaire (`application/octet-stream`, images), 3 dont l'objet est un secret (lot F4), 13 écrites à la main |
| Périmètre | 127 règles `[[scope.rules]]` (chemin en expression régulière, méthodes, service ou raison d'exclusion), lues dans l'ordre ; chemins canoniques retenus sur deux ou trois niveaux (`/me/…` pour les ressources de l'utilisateur connecté, `/users/{id}` et `/groups/{id}` au premier niveau, `/sites`, `/teams`, `/drives`, `/planner`, `/deviceManagement`…) |
| Moyens | OAuth 2.0 (code d'autorisation PKCE S256, locataire en étiquette d'adresse) et connexion d'application `client_credentials`, inchangés |
| Portées | La description de Graph n'en déclare aucune : table des permissions de Microsoft (`microsoftgraph/microsoft-graph-devx-content`, `permissions/new/permissions.json`, licence MIT, recopiée compressée avec sa licence dans `specs/microsoft/permissions/`) lue par le générateur (`[permissions]`) ; chaque opération exige sa permission déléguée de moindre privilège (`User.ReadBasic.All` pour `user_list`), lue pour son chemin (1 517), son alias `/me` ↔ `/users/{id}` ou `/drives/{id}` ↔ `/me/drive`, ou sa collection parente (154) ; les permissions plus larges du même chemin offertes à l'autorisation (`offered_scopes` du moyen `oauth2_code`, 64) ; 53 opérations à permissions d'application seulement et 934 absentes de la table n'exigent aucune portée (refus de Graph en `403` traduit en `CONNECT_SCOPE_MISSING`) ; connexion d'application (`client_credentials`, portée `.default`) : aucune portée contrôlée à l'appel ; les opérations écrites à la main gardent les leurs |
| Entrées | Propriétés de navigation (`x-ms-navigationProperty`) écartées des entrées, sauf celles que Graph exige ou accepte à la création (`[inputs.keep_marked]`, bornées par leur taille sérialisée) : `members` d'une conversation (exigés) et d'une étiquette d'équipe (exigés), `members`, `channels` et `installedApps` d'une équipe, `members` d'un canal, `installedApps` d'une conversation, `hostedContents` des messages de conversation et de canal, `attachments` des messages Outlook ; liaisons OData ajoutées au corps (`[inputs.odata_bind]`) : `members@odata.bind` et `owners@odata.bind` d'un groupe (20 au plus), `template@odata.bind` (exigé) et `group@odata.bind` d'une équipe, `user@odata.bind` (exigé) d'un membre de conversation, d'équipe ou de canal, `teamsApp@odata.bind` (exigé) d'une application installée ou d'un onglet ; `@odata.type` jamais exigé, objets décrits sur 2 niveaux (`[inputs] max_depth`) ; `$select`, `$orderby` et `$expand` en textes à virgules ; règles de `lyxal_core` |
| Effets | 62 actions en `POST` qui ne font que lire (appartenances, recherche, disponibilités, rapports d'Intune) déclarées en lecture (`[effects]`) |
| Pagination, sorties, erreurs | Adresse complète `@odata.nextLink` (`next_url`, 542 listes) ; seules les collections (`value`) sont projetées (`[output] list_keys`), une ressource unique (lecteur, plan, profil…) rend tout son corps ; style d'erreur `graph`, débit déclaré de 10 requêtes par seconde par connexion |
| Libellés | Libellés français des 2 658 opérations générées écrits un à un (`[labels_fr]`, glossaire `scripts/connect/glossaire.toml`) ; libellés anglais relus (`[labels_en]`, les résumés de la description étant souvent trompeurs ou recopiés) ; description `lyxal_i18n` du connecteur mise à jour |
| Cas | Un cas enregistré par opération, plus un `404` et un `429` par service (2 727 fichiers), rejoués par `tests/it/execute.rs` (groupe propre `recorded_cases_microsoft`) |
| Paquet | 9,3 Mio (16 Mio au plus) |
| Version | `0.2.0` (régénération sur la `0.1.0` de la V1, puis entrées obligatoires ajoutées : `members` de `chat_create`, liaisons exigées) |

Opérations écrites à la main gardées : `me` (essai, « qui suis-je »), `organization_get`
(« qui suis-je » d'une connexion d'application) ; Outlook : `mail_send`, `mail_message_list`,
`mail_message_changes` ; agenda : `calendar_event_create`, `calendar_event_list`,
`calendar_event_changes` ; OneDrive : `drive_item_list`, `drive_file_upload`,
`drive_item_changes`. Les 9 opérations générées de mêmes requêtes sont exclues (« écrite à la
main »). Les déclencheurs (`mail_messages` et `calendar_events` par abonnement Graph,
`mail_changes`, `calendar_changes`, `drive_changes` par requête delta) sont inchangés.

Générateur (`scripts/connect/generate.py`), changements de la PR V1-4, essayés par
`scripts/connect/tests/test_generate.py` (classe `LargeApi`), sans changement de la sortie des
autres connecteurs (`--check` rejoué sur tous les connecteurs générés) :

* `[scope]` : périmètre d'une grande API, règles `[[scope.rules]]` (`path` en expression
  régulière sur tout le chemin, `methods`, `service` ou `keep = false` et `reason`), raison des
  opérations sans règle (`[scope] reason`) ; exclusions du périmètre comptées par raison dans
  `coverage.md` au lieu d'être listées une à une ;
* `[inputs] skip_marked` (extensions `x-…` qui écartent une propriété des entrées, comme
  `readOnly`), `never_required` (propriétés jamais exigées) et `comma_lists` (liste `form` sans
  `explode` lue comme un texte à virgules) ;
* `[inputs.keep_marked]` (propriétés marquées gardées pour une opération, exigées ou
  facultatives, bornées par leur taille sérialisée) et `[inputs.odata_bind]` (liaisons
  `<navigation>@odata.bind` ajoutées au corps : une adresse, ou une liste) ;
* `[output] list_keys` (seules clés de liste projetées : une ressource unique rend tout son
  corps) ;
* `[permissions]` (table des permissions de Graph, format de Kibali : permission déléguée de
  moindre privilège exigée par opération, permissions plus larges offertes au moyen
  `oauth2_code` ; empreinte de la table notée dans `coverage.md`) ;
* `[labels_en]` : libellé anglais relu, à la place du résumé de la spécification ;
* description compressée (`<nom>.<suffixe>.gz`) lue décompressée, empreinte du contenu ;
  description YAML lue par le lecteur en C de PyYAML quand il est compilé ; sans PyYAML, la
  génération n'est pas rejouée (comme une spécification absente, `--check` rend 3).

## Décisions prises en PR V1-4, absentes du plan (validées par le CTO le 2026-12-20, délégation)

| Point | Décision |
| :--- | :--- |
| Spécification recopiée compressée | Licence MIT : recopiée avec sa licence, mais en gzip (45 Mio en YAML, 2,1 Mio compressée) ; empreinte du contenu décompressé, égale à celle du fichier publié (`spec_watch.py`) |
| Périmètre | Graph décrit 18 243 opérations (chaque ressource joignable par plusieurs chemins et navigations) : périmètre par règles (`[scope]`) limité aux chemins canoniques des 29 services, sous les limites du paquet (3 000 opérations, 16 Mio) ; chaque exclusion a sa raison, comptée dans `coverage.md` |
| Services de l'inventaire hors de Graph | Power BI, Azure DevOps, Clarity, Dynamics 365 Business Central, Dataverse, Dynamics 365 CRM, Azure Blob Storage, Azure Storage, Azure OpenAI, SQL Server et Cosmos DB ne sont pas des API de Graph (autres hôtes, autres autorisations) : non faits dans `microsoft`, reportés (ROADMAP) ; Word couvert par les fichiers de OneDrive seulement ; Teams Bot par les notifications d'activité seulement |
| Portées | La description ne déclare aucune portée : table des permissions de Microsoft (`microsoft-graph-devx-content`, licence MIT) recopiée compressée et lue par le générateur ; permission déléguée de moindre privilège exigée, plusieurs « least » départagées par le niveau de privilège puis le nom, `AlsoRequires` offertes et non exigées ; chemin absent : son alias (`/me` ↔ `/users/{id}`, `/drives/{id}` ↔ `/me/drive`), puis la collection parente (même méthode, ou la création pour une modification ou une suppression), sinon aucune portée exigée (Graph refuse lui-même : `403` → `CONNECT_SCOPE_MISSING`) ; aucune permission offerte à la connexion d'application (`.default`) |
| Générateur commun modifié | `[scope]`, `[inputs] skip_marked`, `never_required`, `comma_lists` (facultatif : le rendre général changeait Brevo et WhatsApp), `[labels_en]`, descriptions compressées ; aucun changement pour les autres connecteurs (`--check` rejoué) |
| Navigations et `@odata.type` | Propriétés de navigation écartées des entrées (paquet de 52 Mio sinon), sauf celles que la documentation de Graph donne à la création (`[inputs.keep_marked]`, contrôlées par leur taille sérialisée : leurs membres portent des liaisons `user@odata.bind` absentes du schéma) ; liaisons `<navigation>@odata.bind` des créations ajoutées au corps (`[inputs.odata_bind]`) ; `@odata.type`, déclaré exigé par Graph pour le polymorphisme, jamais exigé |
| Profondeur des entrées | `[inputs] max_depth = 2` (comme Google) : au-delà, objet contrôlé par sa taille sérialisée seulement |
| Actions en lecture | 62 actions en `POST` qui ne font que lire déclarées `read` (`[effects]`) : reprises comme des lectures |
| Noms | Noms générés tenus dans `[names]` (deux mots au moins, ressource au singulier, action ou verbe CRUD ; conteneurs `/me`, `/deviceManagement`… en dernier recours) ; collisions avec les opérations écrites à la main levées par le périmètre |
| Libellés anglais | Résumés de Graph souvent faux (« Get open extension » pour une liste de messages) : libellés anglais relus écrits dans `[labels_en]` |
| Contenus bruts | `$value`, contenu d'un fichier, photos, images de marque et contenu OneNote exclus (corps ou réponses binaires : fonctions propres ou flux, ROADMAP) |
| Groupe de rejeu | Groupe propre `recorded_cases_microsoft` (taille) |
| Sorties des ressources uniques | `[output] list_keys = ["value"]` : une lecture sans réponse de collection (lecteur, plan Planner, profil, rapports…) rend tout son corps ; 39 opérations (`me_default_drive_get`, `user_drive_get`, `group_planner_get`, `todo_get`…) ne projettent plus une de leurs propriétés de liste |
| Suivi | `spec_watch.py --fetch` demande `--max-bytes` (description de 45 Mio, 32 Mio permis par défaut) |
| Version | `0.1.1` (régénération sur la `0.1.0` de la V1) |

## Fermeture d'une application avant la destruction de ses secrets (lot C7 ter)

Constat sur le lot CM3 : entre la destruction du secret client (ou de la clé de signature) en
session système et `fn::connect_app_delete`, `fn::connect_connection_create` acceptait encore
l'application ; une connexion pouvait donc naître sur une application dont le secret venait
d'être détruit. Corrigé ainsi :

* **Fermeture dans la même écriture que le contrôle** : `fn::connect_app_signing_key_destroy` et
  `fn::connect_app_secret_destroy` appellent d'abord `fn::connect_app_close` (interne, session
  système), qui refuse `CONNECT_APP_IN_USE` si une connexion non supprimée se sert de
  l'application et, sinon, la passe à `disabled` (`guarded_at` posé) **dans la même
  transaction**, avant toute destruction dans le coffre-fort. La ligne est écrite même si
  l'application est déjà désactivée.
* **Garde du rattachement** (`DEFINE EVENT connect_connection_app_guard` sur
  `connect_connection`) : toute connexion non supprimée qui se rattache à une application
  (création, ou changement d'application à la réautorisation) **écrit la ligne de
  l'application** (`UPDATE … SET guarded_at = time::now() WHERE state = "active"`) ; application
  absente ou désactivée : `THROW "CONNECT_APP_DISABLED"`, la connexion n'est pas écrite.
  L'écriture se fait dans un événement de table parce que l'auteur d'une connexion n'a pas le
  droit de modifier l'application (`connect.app.manage`).
* **Pourquoi une écriture** : sur SurrealDB 3.3.4 (isolation par instantané), une création qui ne
  fait que *lire* l'application et une fermeture qui ne fait que *lire* les connexions sont
  toutes deux validées quand elles sont simultanées. Deux transactions qui *écrivent la même
  ligne* entrent en conflit : une seule est validée, l'autre reçoit l'erreur de conflit
  passagère de la base ; rejouée, elle lit l'état validé (application désactivée :
  `CONNECT_APP_DISABLED` ; connexion vivante : `CONNECT_APP_IN_USE`).
* **Parcours OAuth** : `fn::connect_oauth_consume` (avant tout échange du code) et
  `fn::connect_oauth_complete` (après l'échange) refusent `CONNECT_APP_DISABLED` quand
  l'application du parcours n'est plus active (issue notée sur la session d'autorisation ;
  l'hôte détruit les jetons obtenus, comme pour tout parcours refusé) ; la garde départage une
  fermeture simultanée de la conclusion.
* **Journal et événements** : une écriture de garde seule (`guarded_at` sans changement d'état)
  n'est ni journalisée ni publiée (`connect_app_event`) ; la désactivation par la fermeture
  l'est, comme toute désactivation.
* **Échec de la destruction** : un refus du coffre-fort après la fermeture laisse l'application
  **désactivée** (aucune connexion ne peut s'y rattacher) ; la suppression se rejoue, ou
  `fn::connect_app_update` (`state: "active"`) la rouvre.

Vérifié sur le binaire `surreal` 3.3.4 avec le module installé : sur les moteurs `memory`,
`rocksdb` et `surrealkv`, des courses dirigées (création d'une connexion et fermeture lancées
ensemble, chacune ayant lu avant l'écriture de l'autre) ne valident qu'une des deux
transactions, et 300 (`memory`) puis 100 courses libres par moteur de disque ne laissent jamais
une connexion vivante sur une application fermée ; sans la garde, la même course laisse cet état
dans plus de 97 % des tirages. **Non vérifié** : TiKV (moteur distribué, non disponible dans
l'environnement). Essais : `tests/authentifications.test.surql`, `tests/autorisation.test.surql`,
`tests/it/app_close.rs`, `tests/it/oauth.rs`
(`a_flow_opened_before_its_application_is_closed_concludes_no_connection`).

## Corrections des connecteurs livrés (lot F3)

Aucun connecteur nouveau, aucun code Rust d'exécution ni format de paquet changés ; versions des
connecteurs gardées (jamais livrés). Aucun déclencheur, aucun « qui suis-je » et aucun code du
module ne lisait une sortie changée.

**Règle de sortie** du générateur (`scripts/connect/generate.py`, `Generator.shape`). Une réponse
qui est un objet à **un seul tableau** n'est réduite à ce tableau que dans l'un de ces cas :

1. la liste est **désignée** (`[output.operations]`, `[output] list_keys`, champ GraphQL) ;
2. l'opération est **paginée d'après sa propre description** (paramètres de page, suite rendue par
   sa réponse, en-tête `Link` décrit) ou par son réglage propre ; un style commun à toutes les
   listes (`[pagination] default`) ne prouve rien seul ;
3. la réponse n'est que l'**enveloppe** de la liste : toutes ses autres propriétés sont des
   métadonnées de page, de compte ou de réussite, reconnues par leur nom **et** leur type, ou
   nommées par le connecteur dans `[output] envelope`.

Sinon la réponse est rendue **entière**, et `coverage.md` note les propriétés que la réduction
aurait perdues. Une erreur de ce choix ne perd rien (l'appelant lit la liste sous son nom) ;
l'erreur inverse perdait des données sans le dire. Le nom de l'opération n'est pas un critère :
des noms en `_list` désignent des ressources uniques (`account_detail_list` de HubSpot).

**Règle de pagination** : `offset_limit`, `page_number` et une fin sur page vide
(`stop_on_empty`) comptent les éléments de la page. Déclarées sans liste désignée (ni `output`, ni
`items`, ni réponse en tableau), elles **arrêtent la génération** avec la liste des opérations et
les réglages à écrire.

| Défaut | Opérations corrigées |
| :--- | :--- |
| Ressource unique réduite à son tableau interne (103) | github 32, google 20, hubspot 12, brevo 6, evoliz 3, inqom 3, ringover 3, sellsy 3, sendcloud 3, slack 3, yousign 3, dropbox 2, pennylane 2, stripe 2, algolia, alma, axonaut, la_bonne_alternance, rnb et whatsapp 1 chacun |
| Pagination sans liste désignée (13) | brevo 3, github 3, slack 3, hubspot 2, geoplateforme 1, procore 1 (5 autres, de scaleway et d'infomaniak, déjà corrigées au lot C7 quinquies) |
| Pagination fausse d'une ressource unique | whatsapp `call_permission_get` (`next_url` commun à toutes les listes) |

**Réponse désormais entière et secrets** : les propriétés de chaque sortie changée ont été cherchées
à toute profondeur, dans la description et dans le cas enregistré. Restent réduites : `sepa_payee_bulk_verify`
de Qonto (`proof_token`), `gemini_environment_get` de Google (`customConfig` libre et identifiants des domaines autorisés),
`crm_export_async_task_status_list` de HubSpot (adresse de téléchargement de l'export) et
`repo_copilot_cloud_agent_configuration_get` de GitHub (`mcp_configuration` libre). `feed_get` de GitHub
est **exclue** : sa réponse, même réduite, rendait des adresses privées portant un jeton.

**Contrôles des réponses par `lyxal_core`** (fonctions propres, `connectors/*/functions/`) : les
textes d'une réponse (identifiant du compte, libellé, code d'erreur du fournisseur, attente de
`Retry-After`, curseur, jeton de page) sont contrôlés par `fn::validation_required_string`,
`fn::validation_regex` et `fn::validation_url` ; identifiants, codes et curseurs sont rendus tels
quels, seuls les libellés sont rendus sans espaces autour. Gardent une condition écrite dans la fonction :

* la vérification **élément par élément** des listes des déclencheurs par interrogation (brevo,
  dropbox, github, hubspot, notion, pennylane, qonto, stripe) et des messages de Mailjet : par la primitive, elle
  coûte 4 à 5 fois plus (100 éléments à deux textes : 1,9 ms contre 8,0 ms ; 500 : 5,6 ms contre 28,9 ms ;
  avec une date déjà contrôlée par `fn::validation_iso8601`, 1,3 à 2 fois plus ; SurrealDB 3.3.4, base en mémoire) ;
* ce qui n'est pas une validation : valeur facultative coupée à une longueur (`string::slice`),
  état de la page précédente rendu par la fonction elle-même (`$p.page`), présence d'un en-tête
  `Link` ou d'une adresse de suite, clé de déduplication trop longue remplacée par son empreinte.

## Corrections du lot F6 : Google et Microsoft

Relecture des connecteurs `google` et `microsoft` contre la documentation publique des deux éditeurs.
Aucune opération retirée, cinq ajoutées (plages d'Excel), versions gardées (jamais livrés), **aucun
code d'erreur nouveau**. Aucun essai avec un compte. Les ajouts au format de paquet sont génériques
(`CONNECTORS.md` §4, §5 et §8.2).

**Google** (1 354 opérations modifiées sur 1 762)

| Avant | Maintenant |
| :--- | :--- |
| Une liste vide, que Google omet de sa réponse, échouait en `CONNECT_RESPONSE_INVALID` | `output.empty` : liste vide rendue en `[]` (321 listes) |
| `bigquery_tabledata_list` : lignes tronquées à une page sans le dire | Pages suivies par `pageToken` |
| Fichiers des Drive partagés invisibles, recherche incomplète tue | `supportsAllDrives`, `includeItemsFromAllDrives` ; `incomplete_search` rendu à côté de la liste (`output.keep`, 17 opérations) |
| Business Profile : portée qui n'existe pas dans ses API | `business.manage` |
| Champs que Google exige laissés facultatifs, refus après l'envoi | Exigés avant l'envoi (485 opérations) |
| Textes bornés trop court | Bornes de la documentation |
| Cellules de Sheets en texte ou en nombre refusées par le schéma d'entrée (ajout et mise à jour impossibles) ; même refus pour toute valeur sans type déclaré (attributs d'un compte, instances de Vertex AI) | Tout type JSON admis (`untyped_values`, 36 opérations) |
| Google Ads refusait tout appel (en-tête absent) | `developer-token` joint au jeton vers `googleads.googleapis.com` seulement, `login-customer-id` en entrée (162 opérations) |
| Lot refusé en partie dans un `200` rendu comme un succès | `errors.partial` : `CONNECT_REMOTE_REJECTED`, jamais rejoué (71 écritures) |
| Une portée plus large que celle exigée était refusée | `scopes_any` : l'une des portées que Google accepte suffit (852 opérations) |
| Recherches et calculs en `POST` traités en écriture | En lecture, donc repris après une panne (62 opérations) |
| Date sans décalage ni fuseau acceptée par l'agenda | `zoned` : décalage dans la date, ou `time_zone` ; `send_updates` choisit qui est prévenu |

**Microsoft** (1 261 opérations modifiées sur 2 666, puis 2 671)

| Avant | Maintenant |
| :--- | :--- |
| Colonnes d'une liste SharePoint refusées par le schéma d'entrée | `fields` à clés libres, `columns` à la création de la liste |
| Contenu OneDrive ou SharePoint : la redirection vers le fichier était un échec | `http.redirect` : suivie une seule fois, sans le jeton, vers les hôtes déclarés (`item_content_get`, `version_content_get`) |
| Pièce jointe sans contenu (`contentBytes` absent) | Type dérivé du fichier, contenu en Base64 |
| Planner refusait toute modification (`If-Match` absent) | `if_match` exigé aux modifications et suppressions de plans, compartiments et tâches |
| Plage d'Excel par adresse et session de classeur impossibles | `workbook_worksheet_range_cells` lue, écrite, effacée, insérée, supprimée ; `workbook-session-id` (97 opérations), exigé pour fermer ou prolonger une session |
| Lecture delta jamais reprise | `cursor` rendu en fin de lecture et accepté au passage suivant (25 opérations) |
| `$count` et `$search` sans l'en-tête `ConsistencyLevel` : filtre ignoré ou refus | En-tête exigé avec eux (`requires`), répété sur chaque page |
| Champs de types dérivés refusés (clients d'un rendez-vous, plages d'adresses, messages d'une discussion) | Offerts ; un type de base sans champ est borné par sa taille |
| Adresse de suivi d'une opération longue perdue | En-tête rendu (`output.headers` : `team_create`, `drive_item_copy`) |
| Une permission plus large était refusée | `scopes_any` (1 088 opérations) |

**Autres connecteurs.** Le refus des valeurs sans type déclaré touchait aussi les étiquettes de
`scaleway` (26 opérations) et de `posthog` (28), et les ressources liées demandées à `sellsy` (`embed`, 89) :
même correction, un cas enregistré chacun.

**`developer-token` de Google Ads.** Il se range avec le secret de l'application OAuth
(`{ "client_secret": …, "developer_token": … }` dans `lyxal_secrets`), ou dans `parts` à la création
d'une connexion par compte de service. Absent, l'appel est refusé avant l'envoi
(`CONNECT_SECRET_UNAVAILABLE`, avec le nom de la partie) ; aucun autre service de Google ne le reçoit.

**Reprise d'une lecture delta.** Garder `cursor` tel que rendu et le redonner. C'est une adresse de
Microsoft, appelée avec le jeton de la connexion : elle n'est acceptée que si elle vise la collection
de l'opération (`/users/delta` pour `user_delta`), aux formes que la documentation montre, suivie d'une
chaîne de requête seulement. Toute autre adresse (autre collection, `..`, `%2e%2e`, barre oblique
inversée, `/beta/`, autre hôte) est refusée en `CONNECT_INPUT_INVALID`, rien n'est envoyé : elle
contournerait les portées et les secrets retirés de l'opération. Les trois opérations des déclencheurs
(`mail_message_changes`, `calendar_event_changes`, `drive_item_changes`) suivent la même règle.
Limite : les identifiants de l'adresse (dossier, équipe, lecteur, personne) ne sont pas comparés à ceux des autres
entrées, Microsoft pouvant les rendre sous une autre forme ; les droits du jeton s'appliquent.

**Non corrigé, faute de confirmation dans la documentation.**

| Sujet | Constat |
| :--- | :--- |
| En-tête `MS-APP-ACTS-AS` (Teams, Shifts) | Déclaré déprécié et inutile par Microsoft : non ajouté |
| `Prefer: create-if-missing` | Ne vaut que pour les chemins par `uniqueName`, que nous excluons |
| Rendez-vous de Bookings | La documentation écrit `start` et `end`, la description `startDateTime` et `endDateTime` : les deux sont offerts, à trancher aux essais réels |
| `If-Match` à la suppression des objets uniques de Planner (`planner_delete`, `group_planner_delete`) | Non documenté : offert, non exigé |
| Commentaire d'une alerte de sécurité | La documentation montre une liste à la racine du corps, forme non offerte |
| Opérations sans portée connue (60 de Google, 987 de Microsoft) | Inchangées : une portée devinée bloquerait des appels justes |

## Décisions prises au lot F6, absentes du plan (validées par le CTO le 2026-12-25 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Redirection d'un fichier | Seule exception à « aucune redirection suivie », déclarée par opération : `GET`, une fois, HTTPS, suffixes d'hôtes déclarés, sans jeton ni en-tête ; `lyxal_outbound` n'est pas modifié et n'en suit toujours aucune |
| Refus partiel | Tout le lot est rendu en `CONNECT_REMOTE_REJECTED`, même si des lignes ont été écrites : l'appelant doit relire avant de renvoyer ; le détail des lignes n'est pas rendu |
| Portées en alternatives | Une connexion passe si elle a `scopes` ou l'un des ensembles de `scopes_any` ; `scopes` (la plus étroite) reste celle que l'autorisation demande |
| `developer-token` rangé avec le secret de l'application | Il appartient à l'application déclarée chez Google, pas à la personne qui se connecte |
| `hosts` d'un en-tête joint | L'en-tête secret ne part que vers les hôtes nommés ; ailleurs, le jeton part seul |
| Drive partagés | `supportsAllDrives` et `includeItemsFromAllDrives` toujours envoyés par `drive_file_list` : les résultats comprennent maintenant ces fichiers |
| `send_updates` | Toutes les personnes invitées restent prévenues par défaut (`all`, jusqu'ici imposé) ; l'appelant peut choisir `externalOnly` ou `none` |
| Lectures en `POST` | 62 opérations de Google passées en lecture d'après leur documentation : elles peuvent être répétées |
| Types de base sans champ | Bornés par leur taille au lieu d'être refusés : le détail est contrôlé par Microsoft |
| Portées de `range(address=…)` | `Files.ReadWrite`, prise dans la page de l'opération : la table des permissions ne connaît pas cette adresse |

## Corrections du lot F5 : réponses, listes, jetons et webhooks

Comparaison de nos connecteurs avec les pratiques de projets d'automatisation existants, les
documentations publiques et des appels anonymes en lecture. Aucune opération retirée, aucun
connecteur nouveau, versions gardées (jamais livrés), **aucun code d'erreur nouveau**. Aucun essai
avec un compte.

**Une réponse `2xx` est du JSON** (`src/response.rs`). Une page HTML de maintenance ou de pare-feu
rendue en `200` n'est plus un résultat : tout corps qui n'est pas du JSON échoue en
`CONNECT_RESPONSE_INVALID` (issue inconnue pour une écriture, jamais rejouée), essai d'une connexion
compris. Exceptions déclarées par opération (`output.format`, `CONNECTORS.md` §5) : `text` (exports
CSV, réponses XML d'`insee_series`), `binary` (documents), `any` (contenu que la description ne dit
pas ; jamais une page HTML) et `raw` (connecteur `http` seulement). Réponse vide (`204`, ou `200`
sans corps) : succès sans corps.

**Fin des listes.** Une page plus courte que demandé ne finit une liste que si la taille demandée a
un maximum connu ; sinon la taille n'est plus déclarée et seule une page vide la finit (261 listes de
23 connecteurs, dont `bdnb`, `scaleway`, `infomaniak`, `activecampaign`). `bdnb` rend 10 lignes au
plus par page quelle que soit la demande (vérifié) : `limit` borné à 10. `github` borne `per_page` à
100, maximum documenté.

**Listes tronquées par le service** (`pagination.max_rank`, sortie `truncated`). `recherche_entreprises`,
les portails Opendatasoft et Data Fair refusent de lire au-delà de 10 000 résultats : la page refusée
n'est pas demandée et l'appel réussit avec `truncated: true`, jamais comme une liste complète.

**Listes à virgules.** Une liste que le service lit « a,b,c » partait en paramètre répété dans dix
connecteurs (`pipedrive`, `mailchimp`, `pandadoc`, `weezevent`, `brevo`, `whatsapp`, `trello`,
`posthog`, `data_ademe`, `data_laposte`) : seule une valeur était lue, sans erreur. Ces entrées sont
maintenant des textes à virgules, valeurs admises contrôlées, et le générateur s'arrête sur toute
liste de cette forme laissée sans réglage. `pandadoc` ne reprend plus `metadata`, filtre à nom libre
(`metadata_<clé>`) que l'entrée ne savait pas écrire.

**Attente demandée.** `Retry-After` en date est lu ; un service qui dit son attente autrement la
déclare (`rate_limit.wait`) : `clickup`, `intercom`, `sendgrid`, `bdnb`. Bornée comme `Retry-After`.

**Réponses compressées.** `gzip` non demandé (Mailchimp) décodé par `lyxal_outbound`, la limite de
taille portant sur le contenu décompressé ; autre encodage refusé (`CONNECT_RESPONSE_INVALID`).

**Autorisations OAuth 2.0.** Portées accordées lues que le fournisseur les sépare par des virgules ou
des espaces (GitHub, Pipedrive), sans élargir aucun droit. Un refus rendu dans un `200` (Slack, Zoho,
GitHub) est un refus : `invalid_grant` et ses équivalents documentés passent la connexion à
`reauth_required`. `token_params` accepte un texte fixe du connecteur, et le moyen `oauth2_code` :
`shopify` envoie `expiring=1` à l'échange du code (exigé des applications créées depuis le
1er décembre 2026) et renouvelle son jeton tous les 60 jours au plus tard. `github` offre
`admin:org_hook`, exigée par `org_events`. `hubspot` emploie `/oauth/2026-09/token` et son adresse de
révocation, la version 1 étant retirée le 16 février 2027.

**Zoom.** Un identifiant de réunion ou de webinaire qui commence par `/` ou contient `//` est encodé
deux fois (`double_encode`, 35 opérations) ; les autres ne changent pas.

**Déclencheurs** (webhooks, secret saisi) :

| Connecteur | Déclencheur | Vérification |
| :--- | :--- | :--- |
| `quickbooks` | `events`, `events_legacy` | `intuit-signature`, HMAC-SHA256 du corps en Base64 ; `events` lit le tableau CloudEvents, `events_legacy` l'ancien objet `eventNotifications` ; l'entreprise est dans chaque élément (`intuitaccountid`) |
| `hubspot` | `events` (webhook d'application) | `X-HubSpot-Signature-v3` : méthode, adresse, corps et horodatage ; tableau à la racine ; chaque élément va à la connexion du portail `portalId` ; identifiant réuni de cinq champs, `eventId` seul n'étant pas unique |
| `trello` | `events` | `x-trello-webhook`, HMAC-SHA1 du corps suivi de l'adresse, Base64 ; adresse éprouvée par `HEAD` |
| `intercom` | `events` | `X-Hub-Signature`, HMAC-SHA1 du corps ; adresse éprouvée par `HEAD` |
| `webflow` | `events` | `x-webflow-signature`, HMAC-SHA256 de `horodatage:corps` ; webhooks créés par une application seulement, ceux du tableau de bord n'étant pas signés |
| `box` | `events` | `box-signature-primary`, HMAC-SHA256 du corps suivi de l'horodatage ISO 8601, Base64 ; clé primaire seule |
| `zendesk` | `events` | `x-zendesk-webhook-signature`, HMAC-SHA256 de l'horodatage ISO 8601 suivi du corps, Base64 |

`woocommerce` : la requête d'activation non signée (`webhook_id=<n>`) reçoit `200` et rien n'est
rangé ; tout autre corps non signé reste refusé en `401`. Une requête `HEAD` n'est acceptée que des
déclencheurs qui déclarent `head_ok` ; ailleurs, `404` comme une adresse inconnue.

**Lot d'événements.** Un corps en tableau n'est accepté que d'un déclencheur qui le déclare
(`items: ""`) : signature vérifiée sur le corps entier d'abord, 500 éléments au plus, chacun rangé
et dédoublonné à part.

**Points « à confirmer » réglés** sans compte, par la documentation ou un appel anonyme :

| Connecteur | Constat |
| :--- | :--- |
| `sellsy`, `livestorm`, `factorial`, `monday`, `figma`, `front`, `procore`, `calendly`, `pennylane`, `inqom`, `helloasso`, `hubspot`, `qonto`, `swan` | Le point de jeton lit un formulaire |
| `monday` | OAuth 2.1 avec PKCE S256 exigé ; complexité dépassée rendue en `429` |
| `trello` | En-tête `Authorization: OAuth oauth_consumer_key=…` documenté |
| `pipedrive` | Portées séparées par des virgules, lues ; hôte de l'entreprise rendu dans `api_domain` du jeton |
| `mailchimp` | Signature `t=…,v1=…` documentée, HMAC de `horodatage.corps` |
| `insee_melodi`, `rnb`, `data_ademe` | Adresse de la page suivante complète, absente ou nulle à la fin |
| `linear` | Portées et débit documentés |

Restent **à confirmer aux essais réels** : `figma`, renouvellement (la documentation et les
métadonnées publiques se contredisent, les deux adresses répondent) ; `spendesk`, forme du jeton par
clé d'API ; `axonaut`, `alma`, `ankorstore` et `weezevent`, qui répondent `403` et non `401` sans
identifiant (un jeton expiré ne serait pas renouvelé) ; `zoho_crm`, centres du Japon et du Canada
(non offerts) ; `webflow`, `box`, `zendesk`, `intercom`, `trello`, `hubspot` et `quickbooks`, une
première livraison réelle de chaque déclencheur (dont l'horodatage d'une livraison répétée de
Zendesk) ; `mailchimp`, compression des succès ; `hubspot`, réponse réelle du nouveau point de jeton ;
`shopify`, durée du jeton de renouvellement.

## Décisions prises au lot F5, absentes du plan (validées par le CTO le 2026-12-25, délégation)

| Sujet | Décision |
| :--- | :--- |
| Contenu non décrit | 321 opérations dont la description ne dit pas ce que porte le succès gardent `any` : texte et fichier admis, page HTML refusée ; exiger du JSON y ferait échouer des succès réels |
| Connecteur `http` | `raw` : l'appelant connaît le service qu'il appelle ; refusé à tout connecteur à adresse déclarée |
| Liste coupée | Réussite avec `truncated: true`, plutôt qu'un échec : les données lues sont justes et l'appelant sait qu'il en manque |
| Texte fixe de `token_params` | Écrit dans le connecteur (lettres, chiffres, `_`, `.`, `-` ; 64 au plus), jamais saisi ; à l'échange du code et à la demande d'une application, pas au renouvellement |
| Codes de refus d'autorisation | Liste fermée de cinq codes ; un autre code reste un échec ordinaire, la connexion n'est pas marquée |
| HubSpot corrigé sans régénération | Ses 107 descriptions ne sont pas dans le dépôt : adresses écrites dans `generate.toml` et `connector.json` |
| QuickBooks, webhook saisi | `webhook_manual` : le compte extérieur d'une connexion est la personne, pas l'entreprise ; une application Intuit reliée à plusieurs entreprises reçoit tout sur ce point |
| Trois contenus signés | `body+timestamp`, `timestamp:body` et horodatage ISO 8601 : composés par `lyxal_connect`, HMAC de `lyxal_crypto` inchangé |
| Box, une seule clé | La signature secondaire n'est pas lue : pendant une rotation chez Box, changer d'abord la clé primaire ici |
| `HEAD` et `webhook_id=<n>` | Ils révèlent à qui connaît l'adresse secrète qu'elle existe, rien de plus ; débit limité comme `POST` |
| Listes à virgules | Entrées en texte plutôt qu'en liste ; la garde du générateur couvre tout connecteur généré ensuite ou régénéré |

## Secrets retirés des réponses (lot F4)

Un secret ne passe jamais par une opération déclarée. Jusqu'à ce lot, la règle tenait à la
relecture ; elle est maintenant portée par le format et par deux gardes. Aucun connecteur nouveau,
versions gardées (jamais livrés), aucun code d'erreur, table ni dépendance ajoutés.

* **Format** : `output.redact` d'une opération, noms retirés à toute profondeur ou pointeurs
  (`CONNECTORS.md` §5). Retrait par `src/redact.rs`, appelé par `ConnectClient` sur la réponse
  décodée, en un seul parcours, avant toute fonction SurrealQL, pour les opérations déclarées comme
  pour les fonctions propres, à chaque page et à chaque statut. `ConnectorPackage` refuse une
  entrée mal formée ou qui retire un champ lu par la sortie, la pagination ou l'erreur.
* **Gardes** : le générateur s'arrête sur un champ secret de la description sans choix ; la CI
  relit tous les cas enregistrés (`CONNECTORS.md` §11.2). Preuves : `test_secrets.py` (la garde
  échoue sur un secret non traité), `declared_secrets_are_removed_before_any_function` et
  `a_removed_secret_reaches_neither_the_inbox_nor_the_database` (`tests/it/`).
* **Bilan** : 1 431 opérations de 24 connecteurs livrés retirent des champs, 71 opérations dont le
  secret est tout l'objet sont exclues, 69 exceptions portent leur raison.

| Connecteur | Champs retirés (opérations) | Exclues |
| :--- | :--- | :--- |
| `abby` | jetons d'un document et de Firebase, liens magiques, vignettes signées (71) | — |
| `axonaut` | `user_api_key` (1) | — |
| `boxtal` | — | adresses signées des étiquettes |
| `brevo` | identifiants des flux et des webhooks, valeurs de leurs en-têtes (4) | — |
| `bridge` | — | session d'accompagnement (mot de passe), session de gestion de l'utilisateur |
| `dropbox` | — | adresses temporaires de lecture et de dépôt |
| `factorial` | `access_token`, `download_url` (6) | adresses de documents par lot |
| `github` | `temp_clone_token`, `download_url` des contenus, adresses signées, secrets d'attestation (152) | 18 : jetons et configurations des exécuteurs, rapports Copilot signés |
| `google` | mots de passe, jetons, codes d'accès aux réunions, vignettes signées (139) | 7 : codes de secours, jetons et clés générés |
| `hubspot` | mot de passe des pages (49) | jeton de visiteur, jeton de canal, adresse signée d'un fichier |
| `infomaniak` | `filestash_url` (3) | — |
| `lucca` | jeton et adresses signées des fichiers et portraits (19) | — |
| `microsoft` | mots de passe, secrets d'application, codes de contournement, adresses de téléchargement (322) | ajout d'un mot de passe d'application (2), session de téléversement |
| `notion` | adresses signées des fichiers, `upload_url` (33) | lecture des compétences (archive signée, 2) |
| `pennylane` | adresses publiques des pièces (25) | création d'un webhook (secret), 6 exports comptables |
| `procore` | adresses signées des photos, plans et pièces (166) | PDF d'une observation |
| `qonto` | adresses signées des pièces et relevés (7) | création d'un webhook (secret), affichage d'une carte, lien d'authentification |
| `sellsy` | `sign_key`, `intercom_hash` (6) | — |
| `sendcloud` | `preview_url`, en-têtes d'une connexion d'événements (4) | rapports à adresse signée (2) |
| `shopify` | `cartToken`, `checkoutToken`, `giftCardCode`, résultats d'une opération en masse (33) | téléversement préparé, signature de Flow |
| `slack` | — | envoi d'un fichier (2) |
| `spendesk` | adresses de téléchargement (3) | contrat, bon de commande |
| `stripe` | `client_secret`, `cvc`, numéro de carte, mots de passe et clés des terminaux (347) | 10 : clés et sessions éphémères, liens de connexion, création d'un webhook |
| `sumup` | `passcode` (2) | — |
| `swan` | adresses des documents, des mandats et des factures (16) | lien d'un export |
| `weezevent` | code d'accès d'un module de vente (3) | — |
| `whatsapp` | mot de passe, clé, aperçu signé, adresses de page qui portent le jeton d'accès (18) | contenu d'un flux |
| `yousign` | images d'une pièce d'identité (2) | lien de préparation intégré |

* **WhatsApp** : les adresses `paging.next` de Meta portent `access_token` ; les listes suivent
  désormais `paging.cursors.after` et l'adresse est retirée.
* **Abonnements de webhook** : ils sont écrits en Rust (`src/subscriptions.rs`), qui lit le secret
  dans la réponse et le range dans `lyxal_secrets` ; ils n'appellent aucune opération déclarée.
* **Connecteurs corrigés sans régénération** (description changée ou non retéléchargeable) : abby,
  boxtal, bridge, google, hubspot, notion, pennylane, qonto, shopify, slack, yousign.

## Secrets en entrée (lot P5)

La même règle vaut pour ce qu'une opération demande : un secret se saisit avec les identifiants de la
connexion, dans `lyxal_secrets`, jamais dans une entrée. Le générateur s'arrête sur une entrée au nom
secret sans choix, et la CI lit les entrées de tous les paquets, opérations écrites à la main comprises
(`CONNECTORS.md` §11.2). Bilan : dans 18 connecteurs, 132 opérations perdent des entrées et 28 sont
exclues ; 58 exceptions portent leur raison. Versions gardées : rien n'est livré.

| Connecteur | Entrées retirées (opérations) | Opérations exclues |
| :--- | :--- | :--- |
| `brevo` | identifiants et en-têtes des flux et des webhooks (4) | `sender_validate` |
| `confluence` | `x_atlassian_token` (3), en-tête anti-CSRF désormais fixé à `no-check` | — |
| `dropbox` | mot de passe d'un lien partagé (8) | — |
| `github` | secret, nom et mot de passe d'un webhook, jeton d'un paquet à rétablir (9) | `credential_revoke`, `repo_page_deployment_create` |
| `gitlab` | `approval_password`, `job_token`, `import_url` (6) | — |
| `google` | mot de passe d'une personne, d'un serveur SMTP ou d'une source SFTP, jeton d'un canal d'avis, `jwt` de Drive, jeton d'album, code d'inscription et jeton de module de Classroom, clé d'une base vectorielle, adresses signées d'un appareil, jetons d'établissement (42) | `admin_user_insert`, `business_verification_location_verification_complete`, `gmail_user_setting_cse_keypair_create`, `gmail_user_setting_send_as_smime_info_insert`, `photos_shared_album_join`, `photos_shared_album_leave` |
| `hubspot` | mot de passe d'une page ou d'un article (12) | — |
| `jira` | `password` d'une personne (1) | — |
| `lucca` | — | `file_get` |
| `microsoft` | mots de passe et clés d'une personne, d'une application, d'un lien, d'un domaine ou d'un appareil, clés de produit, secret des avis web, jeton d'achat en volume (25) | `user_create`, `education_user_create`, `me_change_password`, `user_change_password`, `application_add_key`, `application_remove_key`, `service_principal_add_key`, `service_principal_remove_key`, `service_principal_synchronization_set`, `directory_device_local_credential_create`, `directory_device_local_credential_update`, `drive_item_validate_permission`, `vpp_token_create` |
| `sellsy` | `totp_code` (1) | — |
| `shopify` | — | `delegate_access_token_destroy` |
| `stripe` | `client_secret`, `cvc_update`, `pin`, identifiants PayPay (12) | `forwarding_request_create` |
| `sumup` | mot de passe d'un membre (2) | `reader_create`, `reader_setting_update` |
| `taleez` | `visibility_token` (2) | — |
| `todoist` | `invite_code` (1) | — |
| `whatsapp` | code du numéro, jeton de contrôle et adresse d'un webhook (2) | `phone_number_register` |
| `yousign` | code et mot de passe d'un signataire ou d'un document (2) | — |

**Ce qui en découle.** Créer une personne avec son mot de passe (Google Workspace, Microsoft 365) se fait
chez le fournisseur ; Jira crée la personne sans mot de passe et l'invite. Une page HubSpot protégée se
règle dans HubSpot. `hubspot` et `shopify` sont corrigés sans régénération (descriptions changées depuis).

## Connecteurs du lot C9 a : support client, téléphonie, courriel et boutique

Début du lot C9 de l'inventaire (LinkedIn, Acuity Scheduling et la famille Zoho évalués, non écrits :
ci-dessous). Cinq connecteurs **générés** puis relus, en version `0.1.0`. Aucun compte créé, aucune
API appelée avec une clé : essais réels à l'étape finale. Un cas enregistré par opération au moins,
rejoué par `tests/it/execute.rs` (`recorded_cases_lot_c9_a`) ; données et opérations jouées par
`tests/connectors/<id>.test.surql`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `zendesk` | OpenAPI 3.0 de l'API Support, sans licence : **non recopiée**, adresse et empreinte notées | Jeton d'API en `Basic` (`courriel/token`), jeton OAuth en `Bearer`, ou OAuth 2.0 par code avec PKCE (`users:read`) ; étiquette d'adresse `subdomain` | 203 dans 9 services, dont `user_whoami` écrit à la main (`GET /users/me`) ; 498 exclues | 122 lectures, 81 écritures ; 59 listes par l'adresse suivante, `search_export` par curseur ; 3 appels par seconde ; déclencheur `events` (lot F5) |
| `twilio` | Quatre descriptions OpenAPI de `twilio-oai` (API principale, Messaging, Verify, Lookup), licence MIT recopiée | SID du compte et jeton d'accès, ou clé d'API et son secret, en `Basic` ; étiquette d'adresse `account_sid` | 150 dans 9 services, dont `account_whoami` écrit à la main (`GET /Balance.json`) ; 179 exclues | 88 lectures, 62 écritures ; quatre hôtes ; corps de formulaire ; 51 listes par adresse suivante ; 10 appels par seconde ; déclencheur `events` |
| `mailerlite` | Aucune description publique : **écrite par Lyxal** d'après la documentation (`specs/mailerlite/`) | Jeton d'API en `Bearer` | 61 dans 5 services ; 9 exclues | 28 lectures, 33 écritures ; 13 listes par numéro de page, 4 par curseur ; 2 appels par seconde (120 par minute documentés) ; déclencheur `events` |
| `woocommerce` | Aucune description publique : **écrite par Lyxal** d'après la documentation (`specs/woocommerce/`) | Clé client et clé secrète d'un accès REST en `Basic` ; adresse de la boutique saisie (`base_url`) | 106 dans 10 services ; 10 exclues | 54 lectures, 52 écritures ; 14 listes par l'en-tête `Link` ; 3 appels par seconde ; déclencheur `events` |
| `freshdesk` | Aucune description publique : **écrite par Lyxal** d'après la documentation (`specs/freshdesk/`) | Clé d'API en `Basic` (mot de passe `X`) ; étiquette d'adresse `domain` | 94 dans 8 services, dont `user_whoami` écrit à la main (`GET /agents/me`) ; 6 exclues | 48 lectures, 46 écritures ; 16 listes par l'en-tête `Link`, 3 recherches de dix pages au plus ; 1 appel par seconde ; aucun déclencheur |

**Descriptions écrites par Lyxal.** MailerLite, WooCommerce et Freshdesk publient une documentation
précise (adresses, paramètres, exemples de réponses), sans fichier lisible par machine. Les adresses,
les noms, les types et les listes de valeurs y sont repris ; ni phrase ni exemple n'est recopié, et
les valeurs sont fictives. Le générateur les lit comme les autres. Un champ que la documentation ne
montre pas est absent. Le suivi des descriptions (`spec_watch.py`) ne voit donc pas les changements
du fournisseur : relire la documentation avant chaque version.

**WooCommerce, adresse de la boutique.** L'adresse choisie par la personne était déjà exprimable
(`destination: "user_chosen"`, comme le connecteur `http`). Son hôte doit être dans
`http_allowed_hosts` de l'installation : un administrateur l'ajoute pour chaque boutique. L'adresse
est en `https` ; les anciennes boutiques en `http` (OAuth 1.0a) ne sont pas servies.

**Périmètre.** Zendesk : tickets, demandes, personnes, organisations, groupes, champs, règles,
recherche ; hors du lot : centre d'aide, conversations, voix, chat, objets personnalisés, et les
administrations sans intérêt courant (raison de chacune dans `coverage.md`). Twilio : messages,
appels, conférences, enregistrements, numéros, files, consommation, services de messagerie, Verify,
Lookup. MailerLite : contenu des courriels, étapes d'automatisation, modèles et boutiques reportés.
Freshdesk : pièces jointes, import, mise à jour en masse, automatisations et traductions reportées.

**Secrets.** Retirés des réponses, jamais saisis, ou opérations exclues :

* Zendesk : adresses de pièces jointes (`content_url`, `mapped_content_url`) et d'enregistrements
  d'appel, ouvertes sans connexion par défaut ; `html_body` et `content_html` d'un ticket suspendu,
  qui les portent ; `authenticity_token` et `encoded_id` ; mot de passe d'une personne, jetons de
  téléversement jamais saisis ; sessions, jetons OAuth, jetons d'API, mots de passe, webhooks et
  téléversements exclus ;
* Twilio : adresses de rappel (`voice_url`, `sms_url`, `status_callback`…, qui portent souvent des
  identifiants `https://nom:motdepasse@…`), ni rendues ni saisies ; adresse d'authentification
  silencieuse (`sna`) ; comptes et sous-comptes (`auth_token`), clés, jetons, SIP, paiements par
  téléphone, contrôle d'un code reçu, facteurs et clés d'accès de Verify exclus ; code choisi par
  l'appelant, touches composées, mot de passe SIP, passeports et numéro d'identité jamais saisis ;
* MailerLite : secret et adresse de l'étape « webhook » d'une automatisation, adresses d'aperçu et
  de rapport ouvertes sans connexion, adresse du fichier d'un import ; webhooks et appels groupés
  exclus ;
* WooCommerce : clé d'une commande (`order_key`), lien de paiement, liens de téléchargement, champs
  libres des extensions (`meta_data`), mot de passe d'un produit protégé, réglages d'un mode
  d'expédition (clé du transporteur) ; webhooks, moyens de paiement, réglages et état du système
  exclus ;
* Freshdesk : adresses de pièces jointes et d'avatars, HTML des messages et des tickets qui les
  porte (`body_text` et `description_text` sont rendus) ; clés d'API, boîtes de courrier et exports
  de contacts exclus.

Laissés, avec leur raison : `access_tokens`, `apn_credential_sid`, `fcm_credential_sid` et `totp` de
Twilio Verify (réglages ou identifiants, sans valeur secrète) ; SID d'un enregistrement ou d'un
média : il permet d'en recomposer l'adresse, ouverte par défaut chez Twilio tant que le compte
n'exige pas l'authentification (à régler dans la console) ; `customer_ip_address` d'une commande ;
HTML d'un article publié de Freshdesk. Un message lu (SMS, ticket) est rendu tel quel : il peut
contenir un code ou un lien écrit par une personne.

**Effets réels.** Marqués sensibles : envoi d'un message ou d'une réponse, appel, achat d'un numéro,
lancement et clôture d'une vérification, remboursement, envoi d'une campagne, création ou relance
d'un abonné, suppressions. Seule la création d'un ticket Zendesk lit une clé d'idempotence, déclarée
(`idempotency_header`) ; toute autre écriture d'issue inconnue n'est jamais rejouée. `verification_update` de Twilio peut approuver une
vérification sans code. Un remboursement WooCommerce appelle par défaut la banque
(`api_refund: false` l'évite).

**Déclencheurs.** `twilio` → `events` (`X-Twilio-Signature`, HMAC-SHA1 de l'adresse et des paramètres
triés, clé : jeton d'accès du compte, corps de formulaire) ; `mailerlite` → `events` (`Signature`,
HMAC-SHA256 du corps en hexadécimal) ; `woocommerce` → `events` (`X-WC-Webhook-Signature`,
HMAC-SHA256 du corps en Base64). Webhooks créés chez le fournisseur, secret saisi. `zendesk` n'en a
**aucun** : sa signature couvre un horodatage écrit en ISO 8601, que la vérification `hmac` ne lit
pas. `freshdesk` n'en a aucun : ses automatisations envoient sans signature. Les données d'un
webhook sont rangées telles que reçues, champs retirés des opérations compris (`order_key` d'une
commande).

**Évalués, non écrits.**

* **Acuity Scheduling** : écrit au lot C10 a (ci-dessous).
* **LinkedIn** : l'accès aux API utiles (publication d'une organisation) demande l'agrément du
  programme de LinkedIn. Trois manques : la publication rend son identifiant dans l'en-tête
  `x-restli-id`, qu'une sortie déclarée ne lit pas (une fonction propre le peut) ; la version datée
  de l'en-tête `LinkedIn-Version` n'est garantie qu'un an ; les jetons durent 60 jours et leur
  renouvellement est réservé à certains partenaires.
* **Zoho** : Zoho CRM écrit au lot C10 b (ci-dessous) ; les autres services de la famille restent à écrire.

Points **à confirmer aux essais réels** : Zendesk — portées fines (corrigées au lot C10 a) ; Twilio — corps des réponses de Verify et de Lookup ; MailerLite —
bornes de page ; WooCommerce — forme des réponses selon les extensions ; Freshdesk — champs selon le forfait,
débit (50 appels par minute à l'essai).

## Décisions prises au lot C9 a, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Cinq services du lot C9, nommés « C9 a » ; Acuity Scheduling, LinkedIn et Zoho évalués seulement |
| Descriptions écrites par Lyxal | MailerLite, WooCommerce et Freshdesk, d'après la documentation publique : faits seulement, valeurs fictives, sous la licence du crate |
| WooCommerce, adresse choisie | `user_chosen`, soumise aux hôtes permis par l'installation ; `https` seulement |
| Zendesk, portées | `users:read` demandée par défaut ; portées fines par opération ; `write` n'est plus offerte (correction du lot C10 a, ci-dessous) |
| Twilio, moyen `basic` seul | L'identité est le compte de l'étiquette `account_sid` ; ni OAuth 2.0 ni sous-comptes |
| Adresses de rappel de Twilio | Ni rendues ni saisies : la configuration d'un numéro se fait dans la console |
| HTML des messages de Zendesk et de Freshdesk | Retiré (il porte l'adresse des pièces jointes), texte gardé |
| Champs libres d'une commande | `meta_data` retiré partout : une extension y range ce qu'elle veut |
| MailerLite, taille de page | `limit` par défaut : la suite d'une liste par numéro en dépend |
| Freshdesk, recherches | Dix pages au plus, plafond du fournisseur |
| Corrections de la partie « connecteurs livrés » | Filtres contraires retirés, longueurs, listes à virgules, `max_pages` (section ci-dessous) |
| Générateur | Réglages ajoutés : `several_hosts`, `destination`, `max_pages` par liste, `merge_alternatives = "all"`, retrait dans une liste d'objets ; contrôles de la CI |
| Catégorie | `support` ajoutée (Zendesk, Freshdesk) |

## Corrections du lot C9 a aux connecteurs livrés

Restes du lot C8 c et deux défauts vus à sa relecture. Versions gardées (jamais livrées), aucun code
d'erreur, règle du Core ni code Rust d'exécution ajouté.

* **Curseur de page et filtre contraire.** Une opération paginée ne garde que le filtre de son
  curseur ; `before` et `after` restent offerts comme bornes de date à côté d'un numéro ou d'un
  jeton de page.
  * `hubspot` : `before` retiré de 12 listes suivies par `after` ; `after` retiré des 2 listes de
    lignes de HubDB suivies par `offset`.
  * `helloasso` : `continuationToken` retiré de 7 listes suivies par `pageIndex` ; `spendesk` :
    `after` retiré de `account_list` ; `whatsapp` : `last` retiré d'une liste.
  * `slack` : `page` et `count` retirés de `files_info`, `reactions_list` et `team_access_logs`.
    `search_messages` est suivie par numéro de page jusqu'au total : Slack n'y ouvre son curseur
    qu'à la valeur `*`. `files_info` rend le fichier, plus ses seuls commentaires.
  * GraphQL : `last` et `before` retirés des connexions suivies par `first` et `after`
    (`shopify` 102, `iadvize` 14, `swan` 10), du document et des entrées.
* **Textes longs limités à 4 096 caractères.** `[inputs.text_lengths]` : 1 000 000 (HTML, contenu de
  fichier) ou 200 000 (texte). Corrigés : `hubspot`, `qonto` (courriels), `pennylane`, `asana`,
  `github`, `clickup`, `sendcloud`, plus `activecampaign` et un champ de `microsoft` (textes
  effaçables, ou dans un corps qui est une liste) ; `slack` : `user_auth_message` à 40 000, comme le
  texte d'un message (les autres portaient déjà leur limite).
* **Listes à plusieurs valeurs.** Typeform lit `response_type`, `fields` et `answered_fields` en un
  texte à virgules, alors que sa description les déclare en paramètres répétés : `response_list`
  prend le texte `a,b`, chaque valeur de `response_type` toujours contrôlée. ActiveCampaign lit
  plusieurs valeurs sous `filters[…][]` : 4 filtres de `deal_list` et 4 de `task_list` sont des
  listes, écrites à crochets. Le filtre `filters[fields][{fieldId}]` de `contact_list`, envoyé avec
  ses accolades, n'est plus offert.
* **Une seule page rendue sans le dire.** `max_pages` (1 par défaut) manquait à `record_list`
  d'`airtable`, `form_submission_list` et `submission_list` de `jotform` : 50, comme les autres.
* **Contrôles de la CI** : `check_connectors.py` refuse un paramètre contraire au curseur d'une
  opération paginée (`scripts/connect/paging_names.py`, partagé avec le générateur qui l'écarte), et
  une liste suivie page par page sans `max_pages`.

`hubspot`, `pennylane`, `qonto`, `shopify`, `slack` et `iadvize` ne se régénèrent plus à l'identique
(description changée ou assemblée) : déclarations, réglages, cas et `coverage.md` corrigés à la main,
et eux seuls ; la prochaine génération reprendra les mêmes réglages.

## Environnements de test (bacs à sable)

Quinze connecteurs offrent l'environnement de test officiel de leur éditeur. La personne n'a rien à
choisir pour travailler : sans choix, la connexion parle à la **production**. Pour un essai, elle donne
`environment` à la création de la connexion (par clé : `config` de `POST /api/v1/connect/connections` ;
OAuth : `config` de `POST /api/v1/connect/oauth/start`). La valeur est fixée ensuite : pour passer en
production, on crée une autre connexion.

| Connecteur | `environment` | API de test | Autorisation et jeton de test | Source publique |
| :--- | :--- | :--- | :--- | :--- |
| `qonto` | `sandbox` | `thirdparty-sandbox.staging.qonto.co` | `oauth-sandbox.staging.qonto.co` | docs.qonto.com, « Sandbox » et « Base URLs » |
| `lucca` | `test` ou `demo` | `<compte>.ilucca-test.net`, `<compte>.ilucca-demo.net` | `accounts.world.luccasoftware.com`, commun à tous | developers.luccasoftware.com, « Environments » |
| `factorial` | `sandbox` | `api.eu2.demo.factorial.dev` | `id.eu2.demo.factorial.dev` | apidoc.factorialhr.com, « Production and demo » |
| `spendesk` | `sandbox` | `public-api.demo.spendesk.com` | même hôte | developer.spendesk.com, « Quickstart » |
| `helloasso` | `sandbox` | `api.helloasso-sandbox.com` | `auth.helloasso-sandbox.com`, jeton à l'hôte de l'API | dev.helloasso.com, « Environnements » |
| `quickbooks` | `sandbox` | `sandbox-quickbooks.api.intuit.com`, `sandbox-accounts.platform.intuit.com` (« qui suis-je ») | communs à la production | configuration OpenID du bac à sable et SDK d'Intuit |
| `procore` | `sandbox` | `sandbox.procore.com` | `login-sandbox.procore.com` | developers.procore.com, « Development environments » |
| `inqom` | `sandbox` | `api-staging.inqom.com` | `auth-staging.inqom.com` | help.inqom.com, « Authentification partenaire » |
| `fintecture` | `sandbox` | `api.sandbox.fintecture.com` | même hôte | doc.fintecture.com |
| `alma` | `sandbox` | `api.sandbox.getalma.eu` | sans objet | docs.almapay.com, « Authentification » |
| `ankorstore` | `sandbox` | `www.public.ankorstore-sandbox.com` | même hôte | ankorstore.github.io/api-docs, « Testing API » |
| `boxtal` | `sandbox` | `api.boxtal.build` | sans objet | description « API v3 » de Boxtal |
| `legifrance` | `sandbox` | `sandbox-api.piste.gouv.fr` | `sandbox-oauth.piste.gouv.fr` | foire aux questions de l'API, legifrance.gouv.fr |
| `inpi_rne` | `sandbox` | `registre-national-entreprises-pprod.inpi.fr` | connexion au même hôte | documentation technique de l'INPI, « Url d'accès en test » |
| `salesforce` | `sandbox` | `<entreprise>--<bac>.sandbox.my.salesforce.com`, rendu avec le jeton | `test.salesforce.com` | developer.salesforce.com, « OAuth Endpoints » |

* **Étanchéité.** Les hôtes de chaque environnement sont écrits dans le paquet (choix fermé d'hôtes,
  [`CONNECTORS.md`](CONNECTORS.md) §3.1). Appels, « qui suis-je », pages suivantes, abonnements de webhook,
  échange, renouvellement et révocation du jeton restent sur ceux de la connexion ; une adresse de l'autre
  environnement rendue par le service est refusée (`CONNECT_DESTINATION_FORBIDDEN`). Seule exception :
  les hôtes que l'éditeur partage (point de jeton de Lucca, autorisation et jeton d'Intuit), où ce sont les
  identifiants qui diffèrent.
* **Identifiants distincts.** Chaque éditeur donne d'autres identifiants à son environnement de test. Une
  application OAuth est commune à une portée (organisation, sinon installation) : pour garder un essai à
  côté d'une vraie connexion, déclarer l'application de test dans une organisation d'essai.
* **Qonto** exige en plus un jeton de bac à sable (`X-Qonto-Staging-Token`) à chaque requête, demande de
  jeton comprise. C'est la partie `staging_token`, rangée dans `lyxal_secrets` : avec le secret client de
  l'application (`{ "client_secret": …, "staging_token": … }`), ou dans `credentials.parts` d'une connexion
  par clé. Elle ne part que vers les deux hôtes du bac à sable ; absente, l'appel est refusé sans rien
  envoyer ; en production, elle n'est ni demandée ni envoyée.
* **Urssaf Tiers de prestation** : aucun environnement de test documenté publiquement (le portail est
  réservé aux comptes) ; le connecteur ne parle qu'à la production.
* **Non offerts** : bacs à sable payants de Lucca (serveur non publié), bac à sable mensuel de Procore
  (copie d'une entreprise réelle).

Essais : cas enregistrés `<opération>.sandbox.json` et `<opération>.production.json` de chaque connecteur
(hôte de l'appel, de la demande de jeton et de l'appel de connexion), `tests/it/environments.rs` (parcours
OAuth complet des connecteurs à autorisation d'une personne, jeton de bac à sable de Qonto, page
suivante de l'autre environnement refusée).

## Décisions prises pour les environnements de test, absentes du plan (validées par le CTO le 2026-12-25 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Nom et valeurs | Étiquette `environment`, `production` par défaut et `sandbox` pour tous, quel que soit le nom donné par l'éditeur (démonstration, recette, préproduction) ; `test` et `demo` pour Lucca, qui en a deux |
| Choix fermé après une étiquette ordinaire | `https://{account}.{environment.domain}` permis : le texte est un domaine écrit dans le paquet et couvert par `hosts.suffixes` |
| Adresse propre d'une opération | Avec un choix fermé, `http.base_url` prend un texte du même choix, jamais une adresse écrite : le « qui suis-je » de QuickBooks suit l'environnement |
| Jeton de bac à sable de Qonto | `token_request` d'un en-tête joint (`oauth2_code`) et `hosts` d'un en-tête de `composite_key`, partie alors facultative ; en-têtes d'une demande de jeton par `OAuthClient::headers` de `lyxal_outbound` |
| Même compte dans deux environnements | Une connexion par compte extérieur **et par adresse** (`fn::connect_account_key`) : la même personne (même identifiant chez Intuit) relie son bac à sable, puis la production ; de même pour deux entreprises. Auparavant la seconde était refusée (`CONNECT_CONNECTION_EXISTS`) |
| « Qui suis-je » de Lucca | La fonction accepte les trois domaines déclarés : elle ne connaît pas l'environnement ; l'appel, lui, ne quitte pas l'hôte de la connexion |

## Compte extérieur d'une autorisation

Au retour d'une autorisation OAuth, `lyxal_connect` nomme la connexion par son compte extérieur
(`account_id`, `account_label`) et refuse un second lien vers le même compte. La source est, dans l'ordre :
les pointeurs `token_fields` de la réponse du point de jeton, puis le « qui suis-je » du moyen ou du
connecteur. En HTTP générique (`user_chosen`), sans pointeur donné, c'est l'application propre à la
connexion. Un connecteur à hôtes déclarés qui offre `oauth2_code` sans aucune source est refusé par
`ConnectorPackage` (CI, compilation, installation, publication à chaud).

| Connecteur | Compte extérieur | Opération | Source publique |
| :--- | :--- | :--- | :--- |
| `factorial` | entreprise (`company_id`, nom) | `company_whoami` : `GET /api_public/credentials` | <https://api.factorialhr.com/oas> |
| `spendesk` | portefeuille de l'entreprise (`id`, `name`), portée `wallet-summary:read` | `company_whoami` : `GET /v1/wallet-summary` | <https://developer.spendesk.com/public/docs/authentication> |
| `procore` | personne (`id` commun à toutes les entreprises, nom), sans en-tête `Procore-Company-Id` | `user_whoami` : `GET /rest/v1.0/me` | <https://developers.procore.com/api/v1/resource_groups/full_oas?version=1> |
| `inqom` | personne (`sub`, `email`), portées `openid email` | `user_whoami` : `GET /identity/connect/userinfo` du service d'identité de l'environnement | <https://auth.inqom.com/identity/.well-known/openid-configuration> |
| `sumup` (OAuth) | compte marchand du plus ancien accès (code, nom), portée `user.profile_readonly` demandée d'office ; plus de 25 comptes marchands : connexion refusée (`CONNECT_RESPONSE_TOO_LARGE`), clé d'API du compte voulu à la place | `merchant_whoami` : `GET /v0.1/memberships` | <https://developer.sumup.com/resources/account/choose-merchant/> |
| `swan` (jeton d'utilisateur) | personne (`id`, `fullName`) | `user_whoami` : requête `user` | <https://docs.swan.io/developers/using-api/authentication/> |
| `swan` (jeton de projet) | projet (`id`, `name`) | `project_whoami` : requête `projectInfo` | même page |

* **SumUp** : une personne peut avoir accès à plusieurs comptes marchands. Le plus ancien accès accepté
  nomme la connexion, quel que soit l'ordre rendu, suivi du nombre des autres (« Atelier (+1) »). Une clé
  d'API appartient à un marchand que cette lecture ne désigne pas : elle garde la connexion sans compte.
* **Spendesk** : l'autorisation se donne pour **une entreprise**. Donnée pour toute l'organisation, le
  service exige l'en-tête `X-Company-Id`, inconnu à ce moment : la connexion est refusée.
* **À confirmer aux essais réels** : portée demandée par Factorial pour cette lecture (sa description et sa
  page des portées se contredisent ; aucune n'est demandée) ; `GET /me` de Procore avec un compte de
  service ; revendications rendues par Inqom ; `fullName` de Swan (l'identifiant sert de libellé à défaut).

Essais : parcours complets `tests/it/environments.rs` (deux environnements, compte et portées demandées),
`tests/it/addresses.rs` (HTTP générique sans pointeur), `src/package/tests.rs` (refus), cas enregistrés
`company_whoami`, `user_whoami`, `merchant_whoami` et `project_whoami`, `tests/connectors/*.test.surql`.

### Décisions prises pour le compte extérieur, absentes du plan (validées par le CTO le 2026-12-25, délégation)

| Sujet | Décision |
| :--- | :--- |
| Entreprise ou personne | Factorial, Spendesk et SumUp : la connexion porte sur une entreprise ou un marchand ; Procore, Inqom et Swan (jeton d'utilisateur) : la même autorisation ouvre plusieurs entreprises, dossiers ou comptes, la personne est le compte |
| SumUp, plusieurs marchands | Le plus ancien accès accepté, plutôt qu'un refus : identifiant stable d'une autorisation à l'autre |
| SumUp, clé d'API | Pas de « qui suis-je » : deux clés d'une même personne (bac à sable et compte réel) porteraient le même compte et la seconde serait refusée |
| Essai de Factorial, de Spendesk, de Procore et de Swan | L'opération « qui suis-je » sert aussi d'essai : un seul appel à comprendre |
| Règle de refus | Dans `ConnectorPackage` seulement, par où passe tout paquet ; pas recopiée dans `fn::connect_definition_check` |

## Régions : choix fermé d'hôtes (lot M4)

Un connecteur dont le service a un hôte par région ou par centre de données déclare un **choix fermé** :
la personne donne une valeur courte à la création de la connexion (`config.region`), les hôtes complets
sont écrits dans le paquet (format : [`CONNECTORS.md`](CONNECTORS.md) §3.1). La valeur est vérifiée par
l'énumération de `lyxal_core`, fixée avec la connexion, et vaut pour l'API et pour OAuth. Un appel ne
quitte pas l'hôte de sa connexion : une page suivante vers une autre région est refusée.

| Connecteur | `region` (obligatoire) | OAuth |
| :--- | :--- | :--- |
| `intercom` | `us`, `eu`, `au` | autorisation dans la région, jeton à `api.intercom.io` pour toutes |
| `sendgrid` | `global`, `eu` | sans objet |
| `typeform` | `us`, `eu` | `api.typeform.com` pour les deux |

SendGrid ne sert pas toutes ses API en région européenne (campagnes marketing, activité des courriels et
validation d'adresse en sont absentes) : l'appel y est refusé par SendGrid. À confirmer aux essais
réels : hôte des pages suivantes de SendGrid en région européenne (un autre hôte serait refusé).

**Corps d'une page suivante.** Une lecture en POST dont la page suivante est une adresse (`next_url`,
en-tête `Link`) repartait sans ses filtres ; son corps repart maintenant avec chaque page. Prouvé en deux
pages par `tests/it/addresses.rs` (connecteur d'essai) et, pour `singlesend_search`, par
`tests/connectors/sendgrid.test.surql` ; les cas enregistrés ne rejouent qu'une page. Trente-trois
lectures en POST de `microsoft`, marquées paginées par la description sans que la documentation décrive
une page suivante, rendent maintenant leur réponse sans suite.

## Connecteurs du lot P5 : travail d'équipe et développement

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins. Aucun compte créé, aucune
API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `jira` | OpenAPI de l'éditeur, recopiée compressée (`specs/jira/`) | adresse du compte et jeton d'API à portées (`basic`), ou OAuth 2.0 par code ; site désigné par `cloud_id` | 271, dont 151 lectures ; 5 écrites à la main ; 366 exclues |
| `confluence` | OpenAPI des API v2 et v1, non recopiées (adresses et empreinte) | les mêmes que `jira` | 204, dont 122 lectures ; 62 écrites à la main ; 248 exclues |
| `gitlab` | OpenAPI de l'éditeur, version 19.8, non recopiée (adresse et empreinte) | jeton d'accès en `Bearer`, ou OAuth 2.0 par code ; adresse saisie | 373, dont 182 lectures ; 6 écrites à la main ; 1 620 exclues |
| `bitbucket` | Swagger 2.0 de l'éditeur, non recopiée (adresse et empreinte) | adresse du compte et jeton d'API à portées (`basic`), ou OAuth 2.0 par code | 190, dont 113 lectures ; 7 écrites à la main ; 115 exclues |
| `miro` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton de l'application en `Bearer`, ou OAuth 2.0 par code | 80, dont 28 lectures ; 8 écrites à la main ; 125 exclues |
| `smartsheet` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton d'API en `Bearer`, ou OAuth 2.0 par code ; région `us`, `eu` ou `au` | 169, dont 74 lectures ; 2 écrites à la main ; 22 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `jira` et `confluence` : versions en ligne (« Cloud ») seulement. Le jeton d'API doit être créé **avec des
  portées** ; un jeton sans portées est refusé à cette adresse. L'identifiant du site se lit sur
  `https://<site>.atlassian.net/_edge/tenant_info`.
* `jira` : descriptions et commentaires sont au format **ADF** (document JSON d'Atlassian), pas en texte simple.
  Un paragraphe s'écrit `{"type":"doc","version":1,"content":[{"type":"paragraph","content":[{"type":"text","text":"…"}]}]}`.
  Le début d'un temps passé s'écrit `2026-01-15T09:00:00.000+0000`, sans deux-points dans le décalage. La valeur
  d'une propriété de ticket supprimée ou posée en masse doit être un objet ou une liste.
* `gitlab` : même connecteur pour gitlab.com et pour un GitLab installé chez le client, dont on saisit l'adresse. Le
  site doit être joignable depuis Internet. En OAuth 2.0, les portées se saisissent avec l'application : `read_api` pour
  lire, `api` pour écrire.
* `bitbucket` : les mots de passe d'application n'existent plus depuis le 28 juillet 2026 ; il faut un jeton d'API.
* `smartsheet` : API réservée aux offres Business et Enterprise ; un jeton ne vaut que dans sa région.

**GitLab : périmètre.** L'éditeur décrit 1 984 opérations. Le connecteur garde le travail quotidien d'une équipe :
projets, groupes, tickets, demandes de fusion, dépôt, chaînes d'intégration, versions, personnes et recherche.
Restent dehors, avec leur raison dans `coverage.md` : administration du site, registres de paquets, exécuteurs, jetons
et variables secrètes, sécurité, intégrations, imports et IA.

**Aucun de ces services n'offre de clé d'idempotence.** Une écriture d'issue inconnue n'est jamais rejouée : relire
avant de recommencer.

**Écritures sensibles.** Suppressions, droits et partages, fusions, déclenchements de pipelines, envois de courriels
et opérations en masse ; listées dans le `coverage.md` de chaque connecteur.

**Compte de la connexion.** La personne connectée, sans son adresse électronique ; pour `miro`, la personne et
l'équipe du jeton.

**Déclencheurs.** Toutes les interrogations passent toutes les 5 minutes, repartent du curseur et ne signalent rien au
premier passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `jira`, `bitbucket` | `events` | alerte signée (HMAC-SHA256), vérifiée ; secret saisi des deux côtés |
| `gitlab` | `events` | alerte signée ; demande GitLab 19.1 ou plus récent |
| `gitlab` | `events_token` | alerte portant un jeton secret comparé ; pour les sites plus anciens |
| `jira` | `issues_polled` | tickets nouveaux ou modifiés, avec un filtre JQL facultatif |
| `gitlab` | `issues_polled`, `merge_requests_polled` | tickets ou demandes de fusion d'un projet |
| `confluence` | `pages_polled` | pages nouvelles ou modifiées, d'un espace ou du site ; les alertes sont réservées aux modules Connect d'Atlassian |
| `miro` | `boards_polled` | tableaux nouveaux ou modifiés d'une équipe ; Miro a retiré ses alertes le 5 décembre 2025 |
| `smartsheet` | `row_changes` | lignes nouvelles ou modifiées d'une feuille |

| Connecteur | Opérations exclues |
| :--- | :--- |
| `jira` | administration du site, réservées aux modules Connect et Forge, expérimentales, dépréciées, lecture des adresses électroniques |
| `confluence` | administration du site, modules Connect et Forge, offre Atlassian Guard, dépréciées |
| `gitlab` | hors du périmètre ci-dessus, réservées à un administrateur, dépréciées |
| `bitbucket` | clés d'accès, variables des pipelines, exécuteurs, alertes (secret en entrée), modules Connect et Forge, journaux des pipelines |
| `miro` | administration de l'offre Enterprise, versions d'essai, SCIM, envoi de plusieurs fichiers |
| `smartsheet` | alertes (défi non géré, secret rendu), demandes de jeton, fichiers en corps binaire brut |

**Comparaison avec des projets ouverts** (n8n, Activepieces, Pipedream, Airbyte, Nango ; faits seulement) :

| Connecteur | Ce qui a changé ou été confirmé |
| :--- | :--- |
| `jira`, `confluence` | n8n et Nango : même adresse `api.atlassian.com/ex/…/<cloudId>` en OAuth ; eux trouvent l'identifiant tout seuls, ici il est saisi. n8n note qu'un jeton échu y est refusé en `403` ou `404`, pas en `401` |
| `confluence` | Airbyte : même curseur, extrait de l'adresse `_links.next` |
| `gitlab` | n8n, Nango : adresse du site saisie, 100 éléments par page |
| `bitbucket`, `miro` | Nango : mêmes adresses OAuth |
| `smartsheet` | Nango : mêmes régions, plus `smartsheetgov.com` (administration américaine), non reprise |

**Non confirmé sans compte réel** :

* Jira et Confluence : jeton échu (`401`, `403` ou `404`) ; secret du client envoyé dans le formulaire ;
* Confluence : portées anciennes et nouvelles demandées ensemble ; téléchargement d'une pièce jointe ; plus de 1 000
  pages modifiées en cinq minutes (les plus anciennes ne seraient pas signalées) ;
* GitLab : débit ; chemins de fichier à plusieurs dossiers ; artefacts servis par une redirection ; signature des alertes ;
* Bitbucket : portées du jeton nécessaires à chaque opération ;
* Miro : ordre de la liste des tableaux ; plus de 500 tableaux modifiés entre deux passages ;
* Smartsheet : API ouverte pendant l'essai ; portées refusées.

**Essais.** Cas rejoués (`recorded_cases_lot_p5_atlassian`, `recorded_cases_lot_p5`), un fichier SurrealQL par
connecteur ; alertes de GitLab, signée et à jeton (`tests/it/webhook_forms.rs`) ; adresse saisie de GitLab
(`tests/it/typed_address.rs`) ; compte extérieur des cinq autres (`tests/it/environments.rs`).

## Décisions prises au lot P5, absentes du plan (validées par le CTO le 2026-12-30, délégation)

| Sujet | Décision |
| :--- | :--- |
| Jira et Confluence, adresse | Une seule adresse, `api.atlassian.com/ex/…/<cloud_id>`, pour le jeton et pour OAuth ; identifiant du site saisi. Le jeton sans portées n'est pas repris |
| GitLab, périmètre | 373 opérations sur 1 984 |
| GitLab, adresse | Saisie, gitlab.com compris ; application OAuth propre à la connexion |
| GitLab, alertes | Deux déclencheurs : signature d'abord, jeton comparé pour les sites plus anciens |
| Confluence, listes | 59 fonctions propres très courtes, faute d'un curseur lu dans une adresse |
| Bitbucket | Jeton d'API seulement ; mots de passe d'application non repris |
| Secrets en entrée | Retirés ou opération exclue, sur tous les paquets ; choix exigé par le générateur et par la CI (« Secrets en entrée ») |
| Smartsheet, Miro, Confluence | Interrogation à la place d'alertes impossibles à recevoir |

## Connecteurs du lot P10 : caisse et restauration

Cinq connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, catégorie nouvelle `point_of_sale`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `lightspeed_retail` (X-Series) | blocs OpenAPI de la référence réunis, non recopiés (adresse et empreinte) | OAuth 2.0 par code, ou jeton personnel ; boutique en étiquette d'adresse | 196, dont 102 lectures ; 2 écrites à la main ; 22 exclues |
| `lightspeed_restaurant` (K-Series) | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | OAuth 2.0 par code ; environnement de production ou d'essai | 72, dont 50 lectures ; 2 écrites à la main ; 18 exclues |
| `thefork` | OpenAPI des pages de l'éditeur réunies, non recopiées (adresse et empreinte) | connexion d'application (`oauth2_client_credentials`, champ `audience`) | 17, dont 12 lectures ; 2 écrites à la main ; 6 exclues |
| `innovorder` | référence publique convertie en OpenAPI, non recopiée (adresse et empreinte) | identifiant et mot de passe d'intégration (`session`) ; production ou préproduction | 138, dont 84 lectures ; 2 écrites à la main ; 304 exclues |
| `hubrise` | référence publique convertie en OpenAPI, non recopiée (adresse et empreinte) | OAuth 2.0 par code, jeton en `X-Access-Token` | 62, dont 39 lectures ; 2 écrites à la main ; 2 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `lightspeed_retail` : une application non approuvée par Lightspeed se relie à 30 boutiques au plus. Le jeton personnel demande
  l'offre Plus.
* `lightspeed_restaurant` : accès réservé aux partenaires de Lightspeed et aux commerçants approuvés. Une application d'essai ne
  marche pas en production, et l'inverse.
* `thefork` : TheFork remet les identifiants, sur contrat.
* `innovorder` : le compte d'intégration est remis par Innovorder. Il ouvre une enseigne ou des restaurants : le « qui suis-je »
  en donne la liste et les numéros, à recopier dans les autres opérations.
* `hubrise` : une connexion par établissement. HubRise relie déjà beaucoup de caisses et de plateformes de livraison : c'est souvent
  le chemin le plus court. À la connexion, choisir **une seule** des trois portées `location[…]`.

**Données personnelles.** Les événements des interrogations ne portent que des identifiants, des états, des montants et des dates :
ni nom, ni téléphone, ni adresse. Le détail se lit ensuite par une opération, avec le droit qu'il faut.

**Secrets.** Jamais demandés ni rendus : mot de passe d'un client, code personnel d'un équipier à la caisse, carte bancaire, codes
d'appel masqué. Sont exclues les opérations qui les portent, celles qui règlent un webhook, et celles qui rendent la clé d'un
autre logiciel.

**Écritures sensibles.** Commandes, encaissements et annulations ; prix, cartes et stocks, visibles aussitôt par les clients ;
points de fidélité et cartes-cadeaux ; effacement d'un client. La liste est dans le `coverage.md` de chaque connecteur.

**Aucune clé d'idempotence n'est utilisée.** Une écriture d'issue inconnue n'est jamais rejouée : relire avant de recommencer, sinon
la cuisine peut recevoir deux fois la même commande.

**Déclencheurs.** Interrogations seulement, toutes les 5 minutes : elles repartent du curseur et ne signalent rien au premier
passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `lightspeed_retail` | `sales_polled` | ventes nouvelles ou modifiées, suivies par le compteur de version du service |
| `lightspeed_restaurant` | `sales_polled` | ventes terminées d'un établissement, relues depuis deux heures avant le curseur |
| `thefork` | `reservations_polled` | réservations nouvelles ou modifiées d'un restaurant, lues jour par jour ; signalée une fois par jour de modification |
| `innovorder` | `orders_polled` | commandes nouvelles ou modifiées d'un restaurant, relues depuis une heure avant le curseur |
| `hubrise` | `orders_polled` | commandes **nouvelles** seulement : le service ne filtre que sur la date de création, un changement d'état n'est pas signalé |

**Projets ouverts.** Le dossier de référence ne contenait plus les projets d'automatisation au moment de ce lot : aucune
comparaison n'a été faite. Tout vient de la documentation des éditeurs.

**Non confirmé sans compte réel** :

* Lightspeed Retail : ordre des résultats de la recherche au premier passage ; en son absence, la seconde lecture rattrape ;
* Lightspeed Retail : page de `payment_type_list` vidée par un filtre avec une borne nulle ou à zéro alors que d'autres éléments
  restent (la liste s'arrêterait là) ; ordre de `custom_inventory_adjustment_reason_list`, que la référence ne garantit pas
  (au-delà de 100 raisons, un élément pourrait être sauté) ;
* Lightspeed Restaurant : PKCE et authentification du client au point de jeton ; ventes fermées en retard au-delà de deux heures ;
* TheFork : refus d'une réservation inconnue rendu en 404, sur lequel repose l'essai de la connexion ; heure des modifications ;
* Innovorder : **toute la description**, tirée des exemples de la référence ; durée d'une session ; type du numéro d'une commande ;
* HubRise : ordre de la liste des commandes ; fin de liste sans en-tête ; page de la révocation du jeton.

**Essais.** Cas rejoués (`recorded_cases_lot_p10_retail`, `recorded_cases_lot_p10_restaurant`), un fichier SurrealQL par connecteur.

## Décisions prises au lot P10 (validées par le CTO le 2026-12-31, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | `token_params` | La valeur fixe peut être une adresse HTTPS du paquet (`audience` de TheFork) : champ de formulaire, jamais une destination — validé le 2026-12-31 (délégation) |
| 2 | `next_header` | Page suivante lue dans un en-tête (`cursor_param`), pour HubRise — validé le 2026-12-31 (délégation) |
| 3 | Webhooks | Interrogation seule pour les cinq — validé le 2026-12-31 (délégation) |
| 4 | Catégorie | `point_of_sale` ajoutée au catalogue |
| 5 | HubRise | Établissement seulement ; le niveau « compte », qui exige une autre portée, n'est pas repris. Aucune portée par défaut : la personne en choisit une ; créer un catalogue ou une liste de clients demande la quatrième (`all_catalogs.write`, `all_customer_lists.write`) |
| 6 | Innovorder | Restaurants, commandes, cartes, stocks, prix et clients. Exclus : utilisateurs et mots de passe, paiement par carte, accès de caisse, remises à zéro, administration de la plateforme |
| 7 | Lightspeed Restaurant | Sans les réservations de plateforme, les webhooks à mot de passe ni les logiciels hôteliers |
| 8 | Lightspeed Retail | Sans la facturation des partenaires, les règles distantes, les webhooks ni l'envoi d'images |
| 9 | TheFork | Sans les opérations de caisse, qui relèvent d'une autre API, ni le téléphone d'un client dans l'adresse |

## Connecteurs du lot P11 : expédition et places de marché

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, essais SurrealQL dans `tests/connectors/`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `shippo` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton d'API (`ShippoToken`), d'essai ou réel | 58, dont 34 lectures ; 5 écrites à la main ; 15 exclues |
| `back_market` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton du back-office ; plateforme (Europe, Amérique, Asie-Pacifique) ou sa préproduction | 37, dont 26 lectures ; 1 écrite à la main ; 6 exclues |
| `lengow` | OpenAPI inscrite dans la page de l'éditeur, non recopiée (adresse et empreinte) | jeton et secret d'accès (`session`) | 21, dont 15 lectures ; 2 écrites à la main ; 4 exclues |
| `ups` | treize descriptions de l'éditeur réunies, recopiées dans `specs/ups/` | connexion d'application (`oauth2_client_credentials`) ; production ou essai | 31, dont 17 lectures |
| `ebay` | douze descriptions de l'éditeur réunies, non recopiées (adresse et empreinte) | jeton de renouvellement d'un vendeur (`session`), ou application seule pour les données publiques ; production ou bac à sable | 151, dont 100 lectures ; 5 écrites à la main ; 9 exclues |
| `colissimo` | Swagger de l'éditeur, non recopié (adresse et empreinte) | clé d'API (`apikey`) ; production ou essai (`config.environment`) | 9, dont 5 lectures ; toutes à fonctions propres ; 8 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `shippo` : le jeton décide seul du mode : `shippo_test_…` ne facture rien, `shippo_live_…` achète de vraies étiquettes. Un
  accès par appel, et non un compte : Shippo n'offre pas de « qui suis-je » à ce jeton.
* `back_market` : le jeton cesse d'être valable quand le mot de passe du back-office change. Il ne vaut que pour une plateforme.
* `lengow` : une seule connexion couvre toutes les places de marché du client (Amazon, Cdiscount, Fnac…).
* `ups` : un numéro de compte expéditeur UPS est exigé par la plupart des opérations d'envoi.
* `ebay` : l'écran d'accord n'est pas offert : eBay y attend un nom de redirection (`RuName`) à la place d'une adresse. Le vendeur
  remet un jeton de renouvellement, valable dix-huit mois.
* `colissimo` : contrat Colissimo Entreprise obligatoire. Avec `config.environment` à `sandbox`, les étiquettes portent la mention
  « DEMO », leur numéro est factice et rien n'est annoncé. Sans ce réglage, la connexion est en **production**.

**Étiquettes et documents.** Colissimo rend l'étiquette et la déclaration douanière à côté du numéro du colis, en plusieurs parties
(`output.format: "multipart"`, `CONNECTORS.md` §5). La sortie porte `parcel_number` et `documents`, chaque fichier par son nom
(`label`, `cn23`…) : `{ size, content_type, content_base64 }`. UPS rend les siens dans son JSON, Shippo par une adresse.

**Données personnelles.** Les événements des interrogations ne portent que des identifiants, des états, des montants et des dates.
Nom, adresse et téléphone d'un destinataire ne sont ni dans un événement, ni au journal ; ils passent seulement dans l'entrée ou la
sortie d'une opération.

**Secrets.** Jamais demandés ni rendus : carte bancaire (UPS), identifiants d'un transporteur (Shippo), code sécurisé de retour
(Colissimo), jeton de remise protégée (UPS), codes de vérification. L'adresse de l'étiquette de Shippo est rendue, par exception
motivée : c'est elle qui permet de l'imprimer. Celle de Colissimo est retirée, le fichier étant déjà rendu.

**Écritures sensibles.** Elles coûtent ou engagent un envoi : étiquettes, enlèvements, interception d'un colis, remboursements,
prix et stocks visibles aussitôt. Une étiquette Colissimo n'est facturée qu'une fois flashée. Les connecteurs générés listent les
leurs dans leur `coverage.md`. Celles écrites à la main :

* `shippo` : `transaction_create`, `refund_create`, `pickup_create`, `manifest_create` ;
* `lengow` : `product_upsert` ;
* `ebay` : `price_quantity_update`, `stock_quantity_update` ;
* `colissimo` : `label_create`, `mailbox_pickup_plan`, `customs_document_create`, `handover_sheet_create`.

**Aucune clé d'idempotence n'est utilisée.** Une écriture d'issue inconnue n'est jamais rejouée : relire avant de recommencer, sinon
deux étiquettes peuvent être achetées pour le même colis.

**Refus rendus dans un succès.** Shippo (`status: "ERROR"` dans un 201), eBay (élément refusé dans un 200 ou un 207) et Colissimo
(message `ERROR` à tout statut) sont lus comme des refus, avec le numéro du service et jamais sa phrase.

**Déclencheurs.** Interrogations seulement, toutes les 5 minutes : elles repartent du curseur et ne signalent rien au premier
passage. Ni UPS ni Colissimo n'offrent de liste à relire : aucun déclencheur.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `shippo` | `labels_polled` | étiquettes nouvelles |
| `back_market` | `orders_polled` | commandes nouvelles ou modifiées |
| `lengow` | `orders_polled` | commandes nouvelles ou modifiées, toutes places de marché |
| `ebay` | `orders_polled` | commandes nouvelles ou modifiées, relues depuis dix minutes avant le curseur |

**Non confirmé sans compte réel** :

* Shippo : ordre des étiquettes de la liste ; l'adresse d'une étiquette expire (une opération en rend une neuve) ;
* Back Market : en-tête `User-Agent` de forme propre (`BM-…`) demandé par l'éditeur, alors que Lyxal envoie le sien ; débit ; sens
  exact de la date de modification et ordre des commandes ;
* Lengow : ordre et bornes du filtre de date ; taille de la liste des places de marché (4 Mio au plus) ; débit ;
* UPS : débit ; avertissements rendus dans un succès ; longueurs exactes des champs : celles de la description se contredisent,
  Lyxal en retient seulement un maximum large et laisse UPS refuser ;
* eBay : ordre des commandes ; débit ; portées du jeton du vendeur ;
* Colissimo : **tous les noms des fichiers** hors `label` et `cn23` ; place du numéro du colis (deux sont lues) ; environnement d'essai
  en REST, documenté en SOAP seulement (l'adresse REST répond) ; débit.

**Essais.** Cas rejoués (`recorded_cases_lot_p11_marketplaces`, `_ups`, `_ebay`), un fichier SurrealQL par connecteur.

## Décisions prises au lot P11 (validées par le CTO le 2026-12-31, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Curseur | Un curseur `next` égal à celui de la page demandée, dans une page non vide, est refusé (`CONNECT_RESPONSE_INVALID`) |
| 2 | `output.format: "multipart"` | Réponse en plusieurs parties lue en Rust, bornée, à tout statut |
| 3 | `7bit` et `8bit` | Admis comme encodage d'une partie, contenu tel quel comme `binary` (valeur par défaut de la RFC 2045 ; des serveurs SOAP écrivent `8bit`) ; `quoted-printable` et tout autre refusés |
| 4 | Shippo | Jeton d'API seul ; adresse de l'étiquette rendue ; webhooks et comptes de transporteur en écriture exclus |
| 5 | Back Market | Jeton du back-office, déjà encodé ; `User-Agent` propre à chaque marchand non composé (besoin signalé) |
| 6 | UPS | Aucun déclencheur ni essai de connexion ; cartes bancaires retirées ; interception et enlèvement sensibles |
| 7 | eBay | Moyen `session` sur un jeton de renouvellement ; écran d'accord, remboursements et API Finances attendent `RuName` et la signature des messages (besoins signalés) |
| 8 | eBay | Écritures en lot remplacées par des écritures d'un seul élément ; publicité et envois de fichiers laissés à un complément |
| 9 | Colissimo | Environnement choisi par `config.environment`, production par défaut ; `generateToken` et services internes exclus |

## Connecteurs du lot P12 : SMS, marketing et messages

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, essais SurrealQL dans `tests/connectors/`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale. Aucune description n'est recopiée :
adresse et empreinte sont dans chaque `coverage.md`.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `smsmode` | deux OpenAPI de l'éditeur (SMS, gestion) | clé d'API (`x-api-key`) | 29, dont 17 lectures ; 1 écrite à la main |
| `la_growth_machine` | OpenAPI de l'éditeur | clé d'API en `Bearer` | 63, dont 32 lectures ; 5 écrites à la main ; 12 exclues |
| `systeme_io` | blocs OpenAPI des pages de la référence | clé d'API (`x-api-key`) | 172, dont 77 lectures ; 23 exclues |
| `octopush` | blocs OpenAPI des pages de la référence | identifiant et clé d'API en deux en-têtes (`composite_key`) | 47, dont 18 lectures ; 8 exclues |
| `batch` | OpenAPI de la plateforme par projet (2.14) | clé d'API et clé du projet (`composite_key`) | 28, dont 10 lectures ; 2 exclues |
| `customer_io` | OpenAPI de l'éditeur (API App et Track) | clé privée d'un espace de travail en `Bearer` ; région `us` ou `eu` | 230, dont 123 lectures ; 50 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `smsmode` et `octopush` : chaque message est facturé. Les listes de smsmode demandent 100 éléments par page si rien n'est dit. Octopush facture aussi la recherche d'un numéro (HLR, MNP).
* `octopush` : le service ne signe pas ses alertes. Le déclencheur attend un secret dans l'en-tête `x-octopush-token`. Sans moyen
  de l'ajouter dans le compte, le déclencheur ne sert pas.
* `systeme_io` : le webhook se crée dans systeme.io, avec un secret choisi à la main, puis se colle dans Lyxal.
* `batch` : la clé du projet n'est pas la clé d'une application. L'ancienne API par application, dont la clé est dans l'adresse,
  n'est pas reprise. Une requête par seconde.
* `customer_io` : la région est celle du compte et se choisit à la connexion. La clé attendue est une clé privée d'espace de travail,
  pas une clé Track ni une clé de source.

**Écritures sensibles.** Tout envoi de message, tout lancement de campagne, les transferts de crédit, les recherches facturées et
les suppressions de personnes. La liste de chaque connecteur est dans son `coverage.md`. **Aucune clé d'idempotence n'est
utilisée** : une écriture d'issue inconnue n'est jamais rejouée. Relire avant de recommencer, sinon un message peut partir deux fois.

**Refus rendus dans un succès.** Les envois par lot de La Growth Machine, de Batch et de Customer.io rendent un refus élément par
élément dans un 200. Ils sont remplacés par l'opération sur un seul élément. `profile_update` de Batch lit la liste de ses refus.

**Secrets et données.** Jamais demandés ni rendus : codes à usage unique, jetons de session, clés d'API, liens d'aperçu publics,
adresses de téléchargement signées, clés d'abonnement d'un navigateur. Les adresses de rappel ne sont ni saisies ni rendues.

**Déclencheurs.** Les interrogations repartent du curseur et ne signalent rien au premier passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `smsmode` | `replies_polled` | réponses reçues, relues depuis une heure avant le curseur, toutes les 5 minutes |
| `la_growth_machine` | `replies_polled` | réponses des prospects, toutes les 5 minutes |
| `systeme_io` | `events` | webhook saisi, HMAC-SHA256 du corps (`x-webhook-signature`) |
| `octopush` | `events` | webhook saisi, secret partagé (`x-octopush-token`) |
| `batch` | `events`, `event_batches` | webhook saisi, secret partagé (`x-authorization`), un événement ou un lot |
| `customer_io` | `events` | webhook saisi, HMAC-SHA256 de `v0:horodatage:corps` (`x-cio-signature`) |

**Non confirmé sans compte réel** :

* smsmode : fuseau des dates sans décalage ; heure d'arrivée d'une réponse tardive ; débit ;
* La Growth Machine : ordre des conversations ; débit ;
* systeme.io : forme de la signature ; débit ; champs effacés par `null` ;
* Octopush : **en-tête personnalisé possible sur une adresse de rappel** ; forme des alertes ; débit ;
* Batch : secret posé dans l'en-tête par Batch ; forme d'un lot d'événements ;
* Cal.com (lot C12 a) : forme de la liste des membres d'une équipe ;
* Customer.io : **une seule clé privée acceptée par les deux API (App et Track)** ; formes des listes du studio.

**Essais.** Cas rejoués (`recorded_cases_lot_p12_messages`, `_systeme_io`, `_customer_io`), un fichier SurrealQL par connecteur.

## Décisions prises au lot P12 (validées par le CTO le 2026-12-31, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Générateur | Un corps offert seulement en `application/merge-patch+json` déclare ce type de contenu ; le code Rust d'exécution ne change pas |
| 2 | Webhooks | Adresse de rappel d'un envoi jamais saisie ; création d'un webhook qui rend ou reçoit un secret exclue |
| 3 | Lots | Envois dont une partie peut être refusée dans un 200 remplacés par l'opération sur un élément |
| 4 | smsmode | Réponses lues par interrogation : les alertes du service ne sont pas signées |
| 5 | Octopush | Secret partagé dans un en-tête exigé, faute de signature ; sous-comptes, transferts de crédit par jeton et codes à usage unique exclus |
| 6 | Batch | API de la plateforme par projet seule ; téléchargement des exports exclu (redirection vers un hôte non documenté) |
| 7 | Customer.io | API App et Track sous la clé privée ; API Pipelines, liens d'aperçu et envoi de fichiers exclus |

Validé par le CTO le 2026-12-31 (délégation) : `increasing` du style `cursor_param` (`CONNECTORS.md` §5), et le contrôle des listes
qui offrent une entrée de page sans suite déclarée (plan §17.60).

## Lot F7 : suites des listes, déclencheurs lus par date, Innovorder

* **Listes.** Une liste qui a plusieurs pages les suit, ou dit pourquoi dans `[pagination.exceptions]` de ses réglages. 57 suites
  ajoutées ; 44 raisons écrites. Avec une raison, l'appelant demande lui-même la page suivante.
* **`gitlab` et `sage_accounting`.** Un ticket ou un document modifié pendant la lecture n'en fait plus sauter un autre : la page
  suivante repart de la dernière date rendue. Reste une limite : plus de 100 éléments de la même date, à la milliseconde pour GitLab
  et à la seconde pour Sage, sont lus par numéro de page.
* **Dates reçues.** Une date impossible (mois 13) ou entourée d'espaces fait refuser la page en `CONNECT_RESPONSE_INVALID`, au lieu
  d'arrêter l'interrogation sans code : 31 connecteurs repris.
* **`innovorder`.** Trois services de plus : réservations d'un restaurant, messages et notes des convives, rapports comptables
  (e-reporting d'une journée, clôtures de caisse et leurs commandes). Confirmer ou annuler une réservation, supprimer un créneau et publier
  un message sont des écritures sensibles : le convive les voit. Les notes des plats portent le nom du convive.
* **Dans Innovorder**, le numéro de l'application des convives (`deployment_id`) se lit dans le back-office : aucune opération n'en
  donne la liste. Réservations, messages et notes demandent un compte de l'enseigne, pas d'un restaurant. Un restaurant fermé ne rend
  plus son e-reporting : l'exporter avant.

**Non confirmé sans compte réel** :

* suite des listes : `trello` (trois listes d'entreprise), `zendesk` (`audit_list`), `discord` (exceptions d'un événement, demandes
  d'adhésion), `jira` (champs et transitions en lot), `monday` (`notification_list`), `infomaniak` (`mail_address_list`), `hubspot`
  (trois listes du blog), `google` (`books_layer_list`), `guesty` (vues, voyageurs, avis), `cloudbeds` (`group_note_list`) ;
* `sage_accounting` : ordre de la liste triée par `updated_at` ;
* `innovorder` : place des éléments et du total de `reservation_list` et de `dish_rating_list`, décrits en prose ; réponses des règles et
  des créneaux, non décrites.

## Décisions prises au lot F7 (validées par le CTO le 2027-01-01, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Déclencheurs de `gitlab` et `sage_accounting` | Page suivante relue depuis la dernière date rendue, plutôt que le parcours par clé de GitLab : même règle pour les deux, sites anciens compris |
| 2 | Innovorder, trésorerie | Rapport exclu : il est servi par un hôte de production à part, sans adresse de préproduction documentée, et le jeton d'une préproduction y partirait. À reprendre si Innovorder donne cette adresse |
| 3 | Innovorder, export e-reporting | Exclu : jusqu'à 150 secondes, alors qu'un appel s'arrête à 30. Les mêmes chiffres se lisent jour par jour |

## Lot F8 : numéro de page dans le corps, curseur à deux paramètres

Vingt listes où l'appelant demandait lui-même chaque page les suivent maintenant seules : `legifrance` (8), `monday` (8), `posthog` (1)
et `clickup` (3). Détail des trois ajouts au format : `CONNECTORS.md` §5 ; application : plan §17.62.

Une suite qui n'avance pas finit en `CONNECT_RESPONSE_INVALID`. Un programme qui demande une page à la fois (`max_pages` à 1) doit
comparer lui-même deux pages égales : Rust ne voit que les pages d'un même appel.

**Non confirmé sans compte réel** : `clickup`, le dernier commentaire lu n'est pas rendu de nouveau par la page suivante ; `monday`, une
page au-delà de la dernière est vide.

## Décisions prises au lot F8 (validé par le CTO le 2027-01-01, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Numéro posé dans le corps | Il doit être lié à une entrée de l'opération, sinon le paquet est refusé |
| 2 | Deux pages de suite égales | Arrêt en erreur, et non fin silencieuse : la liste serait incomplète sans que personne le sache |
| 3 | `legifrance`, taille de page | Bornée à 100, le maximum que la description donne |

## Connecteurs du lot P13 : avis, visibilité et réseaux sociaux

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, essais SurrealQL dans `tests/connectors/`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale. Aucune description n'est recopiée :
adresse et empreinte sont dans chaque `coverage.md`.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `avis_verifies` | OpenAPI de Skeepers (Verified Reviews) | identifiant et secret (`oauth2_client_credentials`) | 8, dont 7 lectures ; 2 écrites à la main |
| `partoo` | OpenAPI de l'éditeur | clé d'API (`x-apikey`) ; environnement `production` ou `sandbox` | 142, dont 70 lectures ; 27 exclues |
| `trustpilot` | pages de la référence | clé et secret (`oauth2_client_credentials`), ou clé seule pour les données publiques | 77, dont 59 lectures ; 5 exclues |
| `mention` | pages de la référence, version 1.21 | jeton de l'application, ou OAuth 2.0 par code | 35, dont 18 lectures |
| `buffer` | référence GraphQL de l'éditeur | clé d'API, ou OAuth 2.0 par code avec PKCE | 74, dont 39 lectures ; 2 exclues |
| `pinterest` | OpenAPI de l'éditeur (v5) | OAuth 2.0 par code ; environnement `production` ou `sandbox` | 96, dont 69 lectures ; 229 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `avis_verifies` : lire les avis et les notes, demander un avis après un achat. L'API ne permet pas de répondre à un avis.
* `partoo` : une clé porte les droits de la personne qui la crée. Les clés, les jetons de connexion et les mots de passe ne passent
  jamais par une opération.
* `trustpilot` : il faut l'offre payante qui ouvre l'API. La réponse à un avis est publique. L'écran d'accord par code n'est pas offert :
  le compte de l'entreprise suffit.
* `mention` : l'API est une option payante. Créer une alerte consomme le quota de l'offre.
* `buffer` : répondre aux commentaires demande une clé d'API ; l'accès par code ne le permet pas. L'envoi d'un fichier n'est pas repris :
  donner l'adresse publique de l'image. Plusieurs fonctions sont dites « expérimentales » par Buffer et peuvent changer.
* `pinterest` : une application neuve n'a qu'un accès d'essai. Ses épingles vont dans le bac à sable et personne d'autre ne les voit.
  Publier pour de bon demande l'accord de Pinterest, avec une vidéo de démonstration. Un compte d'entreprise est conseillé. La
  publicité se lit mais ne se modifie pas : une écriture y engagerait une dépense.

**Écritures sensibles.** Toute réponse publique à un avis ou à un commentaire, toute publication, tout message, toute demande d'avis, et ce
qui touche aux comptes et aux offres de Partoo. La liste de chaque connecteur est dans son `generate.toml`. **Aucune clé
d'idempotence n'est utilisée** : une écriture d'issue inconnue n'est jamais rejouée. Relire avant de recommencer, sinon une
publication peut paraître deux fois.

**Secrets et données.** Jamais demandés ni rendus : clés d'API, mots de passe, jetons, identifiants du fichier d'un flux de produits
(Pinterest). L'adresse à jeton d'une mention et les adresses d'aperçu signées de Buffer sont retirées des réponses. Un avis porte
le nom de son auteur, parfois son adresse électronique : c'est une donnée personnelle.

**Déclencheurs.** Les interrogations repartent du curseur et ne signalent rien au premier passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `avis_verifies` | `product_reviews_polled`, `brand_reviews_polled` | avis publiés, toutes les 15 minutes |
| `partoo` | `events` | webhook saisi, signature Ed25519 (`x-partoo-signature-v1`) ; le secret saisi est la clé publique de Partoo |
| `partoo` | `reviews_polled` | avis reçus ou modifiés, relus depuis deux jours avant le curseur |
| `trustpilot` | `reviews_polled` | avis d'une entreprise, relus depuis un jour avant le curseur |
| `mention` | `mentions_polled` | mentions d'une alerte, après le plus grand numéro vu |
| `buffer` | `posts_polled` | publications créées, relues depuis cinq minutes avant le curseur |

Pinterest n'en a pas : l'ordre de ses listes n'est pas documenté et aucune ne se filtre par date. Les projets ouverts relisent alors toute
la liste à chaque passage, ce que nous ne faisons pas.

**Non confirmé sans compte réel** :

* Avis Vérifiés : tri des avis de marque par date de publication ; jeton demandé sans portée ;
* Partoo : suite des listes `feedback_result_list`, `feedback_form_list` et `review_invitation_list`, annoncée sans paramètre ; fuseau de
  la date de modification ;
* Trustpilot : champs obligatoires des corps ; taille de page maximale ; fuseau de la date de début ; webhooks, dont la signature n'est
  pas documentée, non offerts ;
* Mention : ordre de la liste avec `since_id` ; `group_id` obligatoire ou non pour créer une alerte ; durée du jeton ; débit ;
* Buffer : portées des étiquettes, modèles et contenus, non rattachées par la référence ; refus de débit rendu dans un 200 ;
* Pinterest : bac à sable ; attente de quelques secondes demandée dans le texte d'un refus 400 des statistiques (Airbyte la lit, nous rendons
  le refus) ; 409 des groupes de produits quand aucun catalogue n'existe.

**Essais.** Cas rejoués (`recorded_cases_lot_p13_reviews`, `_trustpilot_mention`, `_social`), un fichier SurrealQL par connecteur.

**Repli d'un déclencheur : il dure jusqu'à la fin de la passe.** Quand une page n'arrive pas dans l'ordre demandé, le déclencheur
quitte sa lecture habituelle et lit la liste jusqu'au bout. Il n'y revient pas dans la même passe, même si une page suivante est
bien rangée : il sauterait des éléments. Règle née sur `sage_accounting`, appliquée aussi à `gitlab`, `guesty` (lecture par numéro
de page ou par rang) et aux avis de marque d'`avis_verifies` (pas d'arrêt au premier avis déjà vu).

## Décisions prises au lot P13 (validées par le CTO le 2027-01-01, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Descriptions | Trustpilot, Mention et Buffer n'ont pas de fichier OpenAPI : description écrite d'après leur référence publique, sans rien ajouter |
| 2 | Pinterest, publicité | Lecture seule ; 229 opérations exclues, dont toutes les écritures publicitaires et le téléversement de médias par adresse signée |
| 3 | Pinterest, essai | Étiquette `environment` : production par défaut, bac à sable officiel au choix |
| 4 | Pinterest, déclencheur | Aucun, plutôt qu'une relecture de toute la liste |
| 5 | Trustpilot | API « Data Solutions » (autre produit, autre clé) et accord par code non repris |
| 6 | Partoo, signature | Clé publique Ed25519 saisie par le client et vérifiée par le schéma existant ; aucune cryptographie nouvelle |
| 7 | Buffer, commentaires | Réservés à la clé d'API, comme la documentation |

## Connecteurs du lot P14 : signature et documents

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, essais SurrealQL dans `tests/connectors/`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale. Aucune description n'est recopiée :
adresse et empreinte sont dans chaque `coverage.md`.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `docusign` | description de l'éditeur (eSignature v2.1), réduite à un périmètre écrit | OAuth 2.0 par code avec PKCE ; environnement `production` ou `sandbox`, serveur et numéro du compte | 56, dont 36 lectures |
| `dropbox_sign` | OpenAPI de l'éditeur | clé d'API en Basic | 46, dont 23 lectures ; 39 exclues |
| `goodflag` | OpenAPI de l'éditeur (Workflow Manager 1.22) | jeton en Bearer ; adresse de la plateforme saisie | 51, dont 32 lectures ; 24 exclues |
| `universign` | pages de la référence | clé d'API ; environnement `production` ou `test` | 40, dont 17 lectures ; 33 exclues |
| `docuseal` | OpenAPI de l'éditeur | clé d'API ; région `us` ou `eu` | 23, dont 7 lectures ; 3 exclues |
| `pdfmonkey` | pages de la référence | clé d'API | 24, dont 12 lectures |

**Personne ne signe par Lyxal.** Aucune opération ne signe, ne refuse ni n'approuve à la place d'une personne. Aucun lien de signature,
code d'accès ou jeton de signataire n'est demandé ni rendu : l'éditeur écrit lui-même au signataire. La signature dans une page de
Lyxal (« embarquée ») n'est donc pas offerte.

**À savoir avant de proposer un connecteur à un client.**

* `docusign` : le serveur et le numéro du compte se lisent dans Docusign (« Apps and Keys »). Lyxal ne les devine pas. 3 000 appels par
  heure et par compte, et une seule lecture de l'état d'une enveloppe toutes les 15 minutes : préférer le déclencheur. Mettre une
  application en production demande une revue de Docusign.
* `dropbox_sign` : l'API est payante ; le mode d'essai est gratuit et sans valeur légale. Un seul fichier par envoi direct, sinon donner
  l'adresse publique des fichiers.
* `goodflag` : chaque client a son adresse, à faire permettre par l'installation (`http_allowed_hosts`).
* `universign` : mentions de consentement, copies et rappels ne se règlent qu'à la création complète (`transaction_create_full`).
* `docuseal` : le fichier signé se télécharge dans DocuSeal. L'API n'en donne qu'une adresse qui vaut accès : elle est retirée. Les
  instances hébergées par le client ne sont pas offertes.
* `pdfmonkey` : même limite pour le PDF créé. Chaque document compte dans le quota de l'offre.

**Écritures sensibles.** Tout envoi, toute modification d'un envoi, toute relance, toute annulation ; l'envoi en nombre ; l'ajout ou le
retrait d'un signataire ; le fax et l'équipe de Dropbox Sign ; les suppressions. La liste est dans chaque `generate.toml`. S'y ajoutent,
écrites à la main : `signature_request_send_file` (Dropbox Sign) et `transaction_create_from_template` (Universign). **Seul Dropbox Sign
a une clé d'idempotence.** Ailleurs, une écriture d'issue inconnue n'est jamais rejouée : relire avant de recommencer, sinon une personne
reçoit deux demandes.

**Données personnelles.** Une demande de signature porte le nom, l'adresse électronique et parfois le téléphone du signataire. Les
déclencheurs d'interrogation ne rendent que l'identifiant, l'état, les dates et le titre.

**Déclencheurs.** Les interrogations repartent du curseur et ne signalent rien au premier passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `docusign` | `events` | webhook saisi, HMAC-SHA256 (`x-docusign-signature-1`) ; seule la clé n° 1 est lue |
| `docusign` | `envelopes_polled` | changements d'état, toutes les 15 minutes, relus depuis une minute avant le curseur |
| `goodflag` | `events` | webhook saisi, secret partagé dans `x-webhook-secret` |
| `universign` | `transactions_closed` | transactions terminées, relues depuis une heure avant le curseur |
| `docuseal` | `submitters_completed` | documents signés par une personne |
| `pdfmonkey` | `documents_generated` | documents créés, ou en échec |

**Régler le webhook de Docusign** : format JSON (SIM), HMAC activé, **aucune donnée en plus** (ni destinataires ni documents). Sinon le
contenu des contrats entrerait dans la boîte d'arrivée.

Webhooks non offerts : Dropbox Sign (sa signature ne couvre pas le contenu reçu), Universign (signature PS256, que `lyxal_crypto` n'a
pas), DocuSeal et PDFMonkey (le contenu porte des adresses qui valent accès).

**Non confirmé sans compte réel** :

* Docusign : refus de débit rendu en 400 sur d'anciens comptes (nous ne lisons que le 429) ; date d'un événement inchangée quand Docusign
  le renvoie ; nombre total rendu en texte, donc non utilisé ;
* Dropbox Sign : remise à zéro du débit ; page au-delà de la dernière ;
* Goodflag : débit ; en-tête `If-Match` facultatif ; adresse des plateformes d'essai ;
* Universign : débit ; taille d'un fichier ; ordre de la liste ;
* DocuSeal et PDFMonkey : débit ; ordre de la liste.

**Essais.** Cas rejoués (`recorded_cases_lot_p14_docusign_docuseal`, `_dropbox_sign_pdfmonkey`, `_goodflag_universign`), un fichier
SurrealQL par connecteur.

## Décisions prises au lot P14 (à valider par le CTO)

La liste des six connecteurs vient du plan par secteur, validé. Les points suivants n'y étaient pas.

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Signature embarquée | Jamais offerte : elle rendrait un lien qui signe à la place de la personne |
| 2 | Docusign, périmètre | 56 opérations sur 414 : enveloppes, destinataires, documents, modèles, envoi en nombre. Administration, facturation, vues et verrous laissés de côté |
| 3 | Docusign, compte | Serveur et numéro du compte saisis à la connexion, sans second appel automatique |
| 4 | Docusign, webhook | Consigne de ne rien ajouter au message ; rien ne l'impose de notre côté |
| 5 | Dropbox Sign | Clé d'API seulement : l'accord par code exige un champ et une adresse de renouvellement que le format n'a pas |
| 6 | DocuSeal et PDFMonkey, fichiers | Adresses signées retirées, donc pas de téléchargement du fichier final par Lyxal (besoin signalé) |
| 7 | PDFMonkey, métadonnées | Seules les clés documentées sont acceptées ; mot de passe du PDF et clés libres refusés |
| 8 | Universign | Cachets, pièces d'identité et contrôles d'accès omis |
| 9 | Goodflag | Administration, réglages et journaux de la plateforme laissés de côté |

**Besoins signalés, rien n'est commencé** : télécharger un fichier à une adresse signée lue dans une réponse, sans la rendre (DocuSeal,
PDFMonkey) ; vérifier une signature PS256 (Universign, `lyxal_crypto`) ; envoyer `state` à l'échange du code et renouveler à une autre
adresse (Dropbox Sign).

## NAF 2025 : ce qui change en janvier 2027

L'Insee change de nomenclature d'activités. Rien n'est à corriger dans Lyxal : les deux connecteurs rendent ce que le service envoie, et
`fn::validation_ape_naf_code` accepte les deux formes de code. **Ce qui change est la réponse.**

`insee_sirene` (API Sirene 3.11), bascule le **5 janvier 2027** ; données gelées les 2, 3 et 4 janvier :

| Avant | Après |
| :--- | :--- |
| `activitePrincipaleUniteLegale` et `activitePrincipaleEtablissement` : code NAF rév. 2 | code **NAF 2025** pour les unités actives |
| `activitePrincipaleNAF25UniteLegale` et `activitePrincipaleNAF25Etablissement` : code NAF 2025 annoncé | **champs supprimés** ; une recherche `q` ou `champs` qui les cite ne les trouve plus |
| `nomenclatureActivitePrincipale…` : `NAFRev2` | valeur du NAF 2025 non publiée : à relever à l'essai réel |

Les périodes passées gardent leur ancien code. **Toujours lire `nomenclatureActivitePrincipale…` avec le code** : la même suite de
chiffres peut désigner deux activités. Une recherche par code NAF enregistrée avant la bascule est à revoir. L'API Sirene 3.11 est
maintenue jusqu'à mi-2028 ; la version 4, en essai depuis le 13 octobre 2026, n'est pas reprise.

`recherche_entreprises` : le champ `activite_principale_naf25` est temporaire et supprimé à compter du **1er janvier 2027**. Lire
`activite_principale`.

## Connecteurs du lot P9 : hôtellerie et location saisonnière

Cinq connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, catégorie nouvelle `hospitality`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `mews` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | deux jetons posés par Rust dans le corps JSON (`body_key`) ; environnement `production` ou `demo` | 204, dont 96 lectures ; 2 écrites à la main ; 23 exclues |
| `cloudbeds` | OpenAPI des pages de l'éditeur réunies, non recopiées (adresse et empreinte) | clé d'API en `x-api-key` | 277, dont 136 lectures ; 2 écrites à la main ; 38 exclues |
| `guesty` | OpenAPI des pages de l'éditeur réunies, non recopiées (adresse et empreinte) | `oauth2_client_credentials` | 335, dont 155 lectures ; 2 écrites à la main ; 52 exclues |
| `hostaway` | Page de référence de l'éditeur convertie en OpenAPI, non recopiée (adresse et empreinte) | numéro de compte et clé (`oauth2_client_credentials`) | 108, dont 67 lectures ; 2 écrites à la main ; 27 exclues |
| `beds24` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton de renouvellement (`session`), ou jeton de lecture de longue durée | 26, dont 18 lectures ; 2 écrites à la main ; 14 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `mews` : Mews donne le jeton de l'application après avoir vérifié l'intégration ; l'hôtel crée ensuite le sien. Un
  environnement de démonstration public existe : aucune donnée réelle ne doit y être écrite.
* `cloudbeds` : le client crée la clé lui-même et choisit ses droits. Une clé ouvre un établissement, ou tout un groupe. Elle
  expire après 30 jours sans usage.
* `guesty` : cinq demandes de jeton par 24 heures, pas une de plus. Un jeton dure 24 heures et reste en mémoire du serveur : **plus de
  quatre redémarrages dans la journée peuvent bloquer la connexion jusqu'au lendemain**. Même risque avec cinq serveurs.
* `hostaway` : le client crée la clé dans les réglages de son compte. Elle ouvre tout le compte.
* `beds24` : le client crée un code d'invitation, qui fixe les droits et vaut 24 heures ; on l'échange contre le jeton de
  renouvellement sur la page d'essai de Beds24. Cet échange n'est pas une opération du connecteur, car il rend un secret.
  Le jeton de longue durée ne fait que lire et dure 90 jours.

**Données de voyageurs.** Les événements des interrogations ne portent que des identifiants, des états et des dates : ni nom, ni
prix, ni note, ni code de porte. Le détail se lit ensuite par une opération, avec le droit qu'il faut.

**Secrets.** Un numéro ou un jeton de carte bancaire n'est jamais demandé ni rendu. Sont exclus : création et lecture des
webhooks (elles portent leur secret), codes et appareils des serrures, adresses de téléchargement signées, liens d'agenda qui
s'ouvrent sans mot de passe, demandes et échanges de jetons.

**Écritures sensibles.** Paiements, remboursements et factures ; annulations ; prix et disponibilités, qui partent aussitôt
sur les sites de réservation ; messages aux voyageurs ; suppressions. La liste est dans le `coverage.md` de chaque connecteur.

**Clé d'idempotence.** Cinq écritures de `cloudbeds` en portent une (notes, pourboires et disponibilités) ; les autres services n'en
documentent pas. Une écriture d'issue inconnue n'est jamais rejouée : relire avant de recommencer, sinon un voyageur peut être
débité deux fois.

**Compte de la connexion.** L'établissement (`mews`, `cloudbeds`, ou l'organisation quand la clé en ouvre plusieurs), ou le
compte (`guesty`, `hostaway`, `beds24`).

**Déclencheurs.** Les interrogations passent toutes les 5 minutes, repartent du curseur et ne signalent rien au premier
passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `mews` | `reservations_polled` | réservations nouvelles ou modifiées, relues depuis dix minutes avant le curseur, par fenêtres de 85 jours |
| `cloudbeds` | `events` | alerte vérifiée par un secret partagé dans l'en-tête `x-webhook-secret`, tiré par Lyxal et réglé à l'abonnement |
| `cloudbeds` | `reservations_polled` | réservations nouvelles ou modifiées, d'établissements choisis ou de tous |
| `guesty` | `events` | alerte signée par Svix (secret `whsec_…` donné par Guesty) |
| `guesty` | `reservations_polled` | réservations nouvelles ou modifiées, d'un logement ou de tous |
| `hostaway` | `reservations_polled` | réservations nouvelles ou modifiées, d'un logement ou de tous |
| `beds24` | `bookings_polled` | réservations nouvelles ou modifiées, relues depuis dix minutes avant le curseur |

Les webhooks de Mews et de Beds24 n'ont pas de signature publiée ; ceux de Hostaway portent un identifiant et un mot de passe
en `Basic`, que Lyxal ne vérifie pas. Ils ne sont pas offerts.

**Projets ouverts.** Le dossier de référence ne contenait plus les projets d'automatisation au moment de ce lot : aucune
comparaison n'a été faite. Tout vient de la documentation des éditeurs.

**Non confirmé sans compte réel** :

* Mews : forme du curseur des pages ; date de fin dans le futur acceptée par le filtre de modification ;
* Cloudbeds : fuseau et ordre exact des dates de modification, borne de début incluse ; certaines modifications n'y
  apparaissent pas toujours, dit l'éditeur ; taille de page la plus grande de cinq listes ; forme des listes dans les formulaires ;
* Guesty : enveloppe de la liste des logements ; identifiant du compte ; champs bancaires selon le pays ;
* Hostaway : fuseau des dates ; attente d'une seconde après l'émission d'un jeton ; adresses de deux opérations prises dans les
  exemples ; champs absents d'une modification gardés ou effacés ;
* Beds24 : coût en crédits de chaque lecture (100 crédits par 5 minutes).

**Essais.** Cas rejoués (`recorded_cases_lot_p9`), un fichier SurrealQL par connecteur.

## Décisions prises au lot P9 (validées par le CTO les 2026-12-30 et 2026-12-31, délégation)

| N° | Sujet | Décision |
| :-: | :--- | :--- |
| 1 | Mews | Jetons posés dans le corps par Rust (`body_key`, plan §17.55) — validé le 2026-12-30 (délégation) |
| 2 | Beds24 | Lecture et écriture ; connexion en `GET`, secret en en-tête seulement — validé le 2026-12-30 (délégation) |
| 3 | Smoobu | Non réalisé : signature propre de chaque requête — validé le 2026-12-30 (délégation) |
| 4 | Catégorie | `hospitality` ajoutée au catalogue |
| 5 | Cloudbeds | Clé d'API seule ; OAuth 2.0, réservé aux partenaires, n'est pas repris. API des agences en ligne, de la place de marché et des moyens de paiement laissées de côté |
| 6 | Guesty | Suppression groupée, exports par courriel, codes de serrure et liens d'agenda exclus |
| 7 | Hostaway | Rien au-delà de la page publique |
| 8 | Beds24 | Suppression de réservations par lot et paiement par carte exclus |
| 9 | Événements | Ni nom, ni prix, ni note, ni code de porte |

## Connecteurs du lot P8 : RH et recrutement

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, catégorie `hr`. Aucun compte créé,
aucune API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `welcome_to_the_jungle` | Pages de Welcome Kit réunies en OpenAPI, non recopiées (adresse et empreinte) | jeton en `Bearer`, demandé à l'éditeur | 33, dont 21 lectures ; 1 écrite à la main ; 3 exclues |
| `teamtailor` | Collection publique de l'éditeur convertie en OpenAPI, non recopiée (adresse et empreinte) | clé d'API sous le gabarit `Token token={token}` ; région `eu` ou `na` | 197, dont 112 lectures ; 2 écrites à la main ; 2 exclues |
| `personio` | OpenAPI des pages de l'éditeur (API v2) réunie, non recopiée (adresse et empreinte) | identifiant et secret d'API (`oauth2_client_credentials`) | 69, dont 45 lectures ; 6 exclues |
| `hibob` | OpenAPI des pages de l'éditeur réunie, non recopiée (adresse et empreinte) | identifiant et jeton d'un utilisateur de service, en `Basic` | 202, dont 108 lectures ; 1 écrite à la main ; 32 exclues |
| `recruitee` | Page de référence de l'éditeur convertie en OpenAPI, non recopiée (adresse et empreinte) | jeton personnel en `Bearer` ; entreprise saisie | 227, dont 70 lectures ; 48 exclues |
| `workable` | OpenAPI des pages de l'éditeur réunie, non recopiée (adresse et empreinte) | jeton d'accès en `Bearer` ; sous-domaine saisi | 101, dont 60 lectures ; 1 écrite à la main ; 6 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `welcome_to_the_jungle` : le client demande son jeton à l'éditeur par un formulaire, en choisissant ses droits. La
  référence de l'API est celle de Welcome Kit, le logiciel de recrutement ; elle ne dit rien d'autres produits.
* `teamtailor` : une clé porte ses droits (lecture, écriture, lecture des candidats) et ne marche que dans sa région.
* `personio` : un administrateur crée une intégration dans la place de marché de son compte et coche les droits. Une demande
  du salaire d'une personne se fait personne par personne.
* `hibob` : l'administrateur crée un « utilisateur de service » et le met dans un groupe de droits ; sans droit, un champ
  est absent de la réponse, sans erreur.
* `recruitee` : le jeton a les droits de la personne qui le crée. Il n'expire pas : à révoquer à son départ.
* `workable` : une requête par seconde. Une grande liste est donc longue à lire.

**Données de salariés et de candidats.** Ces six services portent des données très personnelles (santé par les absences,
salaire, identité, candidatures). Les événements des interrogations ne portent que des identifiants, des états et des
dates : ni nom, ni adresse, ni motif d'absence. Le détail se lit ensuite par une opération, avec le droit qu'il faut.

**Secrets et liens personnels.** Retirés des réponses : adresses de CV, de lettre, de photo et de fichier, jetons de
vidéo, adresses d'agenda personnel, adresses électroniques qui ouvrent une candidature. Jamais offertes : créer ou modifier un
webhook de Personio (la demande porte un jeton), lire son secret de signature, abonnements de Workable.

**Écritures sensibles.** Suppressions ; fiches, contrats, salaires, comptes bancaires et titres de séjour (Personio, Hibob) ;
décisions sur une offre, une absence ou un recrutement (Workable, Recruitee, Teamtailor) ; courriel à un candidat, entretien
fixé ou annulé, publication ou retrait d'une offre ; modèles de messages et réglages de confidentialité (Teamtailor). La liste
est dans le `coverage.md` de chaque connecteur. Signer une évaluation de Workable à la place d'une personne n'est pas offert.

**Aucun de ces services ne documente de clé d'idempotence.** Une écriture d'issue inconnue n'est jamais rejouée : relire avant
de recommencer.

**Compte de la connexion.** L'entreprise pour `teamtailor`. Les cinq autres n'ont pas d'opération qui rende à coup sûr un
identifiant de compte (Workable rend la liste des comptes ouverts au jeton) ; l'essai de la connexion est une lecture simple.

**Déclencheurs.** Les interrogations passent toutes les 5 minutes, repartent du curseur et ne signalent rien au premier
passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `welcome_to_the_jungle` | `candidates_polled` | candidats d'**une** offre, nouveaux ou modifiés ; le filtre est au jour : relecture depuis la veille du curseur |
| `teamtailor` | `job_applications_polled` | candidatures nouvelles ou modifiées, relues depuis dix minutes avant le curseur |
| `personio` | `events` | alerte signée dans `x-personio-webhook-signature`, heure dans `x-personio-webhook-timestamp` |
| `hibob` | `time_off_requests_polled` | demandes de congé créées, annulées, supprimées ou en attente ; relecture depuis la veille du curseur, 180 jours au plus |
| `recruitee` | `events` | alerte signée dans `x-recruitee-signature` |
| `workable` | `candidates_polled` | candidats nouveaux ou modifiés, relus depuis dix minutes avant le curseur |

Hibob signe ses webhooks en HMAC-SHA512, que Lyxal ne vérifie pas ; Workable ne documente aucune signature ; Welcome to the
Jungle ne documente aucun webhook. Ils ne sont donc pas offerts.

**Comparaison avec des projets ouverts.** Airbyte lit Workable, Recruitee, Teamtailor et Hibob avec les mêmes adresses et les
mêmes moyens : cela confirme l'identifiant d'entreprise dans l'adresse de Recruitee, l'en-tête de version de Teamtailor et la
page suivante de Workable. Il ne couvre que quelques listes et les relit entières à chaque fois. Welcome to the
Jungle n'est dans aucun d'eux.

**Non confirmé sans compte réel** :

* Welcome to the Jungle : débit admis ; effet exact du filtre par date ;
* Teamtailor : écriture du numéro de page ; droits d'une clé ;
* Personio : API ouverte pendant l'essai ; alerte reçue pendant une rotation du secret (deux signatures séparées par une virgule, non
  lues : l'alerte serait refusée) ;
* Hibob : fuseau des dates ; droits d'un utilisateur de service ;
* Recruitee : paramètres d'une écriture lus dans le corps ; alerte d'essai envoyée à la création du webhook ; débit ;
* Workable : API ouverte pendant l'essai (une source extérieure la dit réservée aux offres payantes).

**Essais.** Cas rejoués (`recorded_cases_lot_p8`), un fichier SurrealQL par connecteur.

## Décisions prises au lot P8, validées par le CTO le 2026-12-30 (délégation)

| Sujet | Décision |
| :--- | :--- |
| Teamtailor, Recruitee, Welcome to the Jungle | Description écrite par conversion de la documentation publique ; non recopiée dans le dépôt |
| Personio | API v2 seule ; l'API v1, plus ancienne, n'est pas reprise |
| Personio, webhooks | Créés hors du connecteur : la demande porte un jeton et la réponse un secret |
| Hibob, webhooks | Non offerts ; interrogation des congés. HMAC-SHA512 : à décider par le CTO |
| Workable, webhooks | Non offerts : aucune signature documentée |
| Recruitee, périmètre | Recrutement seul ; réglages de l'application web, droits d'accès et exports laissés de côté |
| Welcome to the Jungle, interrogation | Une offre par abonnement : l'API ne liste les candidats que d'une offre |
| Événements | Ni nom, ni adresse, ni motif d'absence |

## Connecteurs du lot P7 : formation

Cinq connecteurs, en version `0.1.0`, un cas enregistré par opération au moins, catégorie nouvelle `training`. Aucun
compte créé, aucune API appelée avec des identifiants : essais réels à l'étape finale. **Digiforma n'est pas fait** : son
schéma ne se lit qu'avec un compte (`CONNECTEURS_A_VENIR.md`).

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `learning360` | OpenAPI des pages de l'éditeur (API v2) réunie, non recopiée (adresse et empreinte) | identifiant et secret d'API échangés contre un jeton (`session`) ; région `eu` ou `us` | 148, dont 56 lectures ; 3 écrites à la main ; 12 exclues |
| `edusign` | OpenAPI des pages de l'éditeur réunie, non recopiée (adresse et empreinte) | clé d'API en `Bearer` | 240, dont 83 lectures ; 1 écrite à la main ; 13 exclues |
| `wedof` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | clé d'API dans `x-api-key` | 228, dont 96 lectures ; 5 écrites à la main ; 20 exclues |
| `dendreo` | OpenAPI de l'éditeur (API V2), non recopiée (adresse et empreinte) | clé d'API et identifiant du compte (`composite_key`, en-têtes `authorization` et `of`) | 85, dont 39 lectures ; 2 écrites à la main ; aucune exclue |
| `moodle` | Écrit à la main d'après les fonctions que Moodle 4.5 déclare | jeton de service web (`body_key`) ; adresse du site saisie | 55, dont 27 lectures |

**À savoir avant de proposer un connecteur à un client.**

* `learning360` : deux adresses, Europe et États-Unis. L'envoi d'un cours SCORM reste à faire dans 360Learning.
* `edusign` : l'API et les webhooks font partie des offres supérieures. Une clé se crée dans Settings → API & MCP ;
  25 clés au plus par établissement.
* `wedof` : la voie documentée vers les dossiers CPF, la Caisse des Dépôts ne publiant pas d'API. Une clé voit ce que
  voit son organisme. Valider, refuser ou facturer un dossier agit sur le vrai dossier du stagiaire.
* `dendreo` : l'API V2 est jeune ; **contacts, créneaux, inscriptions et règlements n'y sont pas encore**, seulement dans la
  V1. L'offre du client fixe un nombre de requêtes.
* `moodle` : un administrateur active les services web et choisit, dans un « service », les fonctions que le jeton peut
  appeler. Une fonction non choisie est refusée. Le site doit être joignable en HTTPS et son hôte permis par l'installation.

**Jeton de Moodle.** Moodle le lit dans l'adresse ou dans le corps, jamais dans un en-tête. Rust le prend dans le
coffre-fort et le pose dans le corps du formulaire (moyen `body_key`) : il n'est ni dans l'adresse, ni dans le journal
d'accès du serveur du client, ni dans les erreurs et le journal de Lyxal. Aucune opération ne le demande ni ne le voit.

**Aucun de ces services n'offre de clé d'idempotence.** Une écriture d'issue inconnue n'est jamais rejouée : relire avant
de recommencer.

**Secrets et liens personnels.** Retirés des réponses : liens de signature et codes de présence (Edusign), liens
personnels des apprenants (Wedof, Dendreo), clé d'inscription d'un groupe et mot de passe d'un test (Moodle). Jamais
saisis : mots de passe, lien de connexion automatique, clé d'inscription. Exclues : les opérations dont c'est le seul objet.

**Écritures sensibles** (listées dans le `coverage.md` de chaque connecteur généré). Dans tous : suppressions.

* Wedof : tout ce qui change l'état officiel d'un dossier de formation ou de certification, d'un partenariat ou d'une session
  de jury ; présence déclarée ; notes ; facturation ; messages et modèles de messages ; webhooks, qui envoient les données
  des apprenants à une adresse libre.
* Edusign : présences, retards et absences justifiées ; feuille effacée, verrouillée ou rouverte ; envois aux apprenants et
  aux signataires ; administrateurs et réglages ; webhooks.
* Dendreo : comptes du personnel. L'API n'offre ni assiduité, ni envoi en masse.
* Moodle : désinscriptions, rôles et messages.

**Compte de la connexion.** L'établissement (`edusign`), l'organisme par son SIRET (`wedof`), le site et la personne du jeton
(`moodle`). `learning360` et `dendreo` n'ont pas d'opération qui le dise.

**Déclencheurs.** Les interrogations passent toutes les 5 minutes, repartent du curseur et ne signalent rien au premier
passage ; leurs événements ne portent ni nom ni adresse électronique.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `learning360` | `events` | alerte signée au format Standard Webhooks (`webhook-id`, `webhook-timestamp`, `webhook-signature`) |
| `edusign` | `events` | alerte signée dans `x-edusign-hmac` ; le secret est le « Client Secret » d'une application Edusign, pas la clé d'API ; aucun identifiant d'envoi, une alerte répétée est reconnue par son contenu |
| `wedof` | `registration_folders_polled`, `certification_folders_polled` | dossiers de formation modifiés ; dossiers de certification dont l'état change |
| `dendreo` | `actions_de_formation_polled`, `participants_polled` | fiches nouvelles ou modifiées |
| `moodle` | `submissions_polled` | devoirs remis ou modifiés, pour les devoirs choisis |

Wedof et Dendreo ont des webhooks, mais aucun des deux ne publie le calcul de sa signature : ils ne sont pas offerts.

**Comparaison avec des projets ouverts.** Moodle : Pipedream passe le jeton et les paramètres dans l'adresse ;
ici tout est dans le corps, sauf le nom de la fonction. Edusign : Pipedream utilise la même clé en `Bearer`. Wedof : Activepieces reçoit les
webhooks sans vérifier leur signature ; ici l'interrogation les remplace. 360Learning et Dendreo n'y sont pas : seule la
documentation de l'éditeur fait foi.

**Non confirmé sans compte réel** :

* 360Learning : clé d'API ouverte pendant l'essai ;
* Edusign : numéro de page des documents (`offset`) ; taille d'une pièce jointe ;
* Wedof : taille maximale d'une page ; débit ; tri par date de modification ; calcul de la signature des webhooks ;
* Dendreo : fuseau des dates de modification ; signature des webhooks ;
* Moodle : versions antérieures à 4.5 ; appels par un site derrière un pare-feu ; API REST nouvelle de Moodle 5.3, distincte
  des services web utilisés ici.

**Essais.** Cas rejoués (`recorded_cases_lot_p7`), un fichier SurrealQL par connecteur.

## Décisions prises au lot P7, absentes du plan (validées par le CTO le 2026-12-30, délégation)

| Sujet | Décision |
| :--- | :--- |
| Moodle, jeton | Moyen `body_key` : posé par Rust dans le corps du formulaire, jamais dans l'adresse |
| Moodle, paquet | Écrit à la main : une seule adresse pour toutes les fonctions, ce que le générateur ne sait pas distinguer |
| Moodle, périmètre | 55 fonctions courantes ; un objet par appel, pour qu'un refus ne porte que sur lui |
| Moodle, création d'une personne | Mot de passe créé et envoyé par Moodle, jamais saisi |
| Dendreo | API V2 seule ; la V1 n'a pas de description lisible par machine |
| Dendreo et Wedof, alertes | Interrogation : calcul de la signature non publié |
| Wedof, `GET /users/me` | Jamais appelé : il rend les clés d'API ; l'organisme sert de compte |
| Catégorie | `training` (« Formation ») |
| Digiforma | Non fait : introspection refusée sans compte |

## Connecteurs du lot P6 : terrain, artisans et transport

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins. Aucun compte créé, aucune
API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `kizeo_forms` | Description écrite par Lyxal d'après la documentation publique (`specs/kizeo_forms/`) | jeton d'API, posé tel quel dans `Authorization` | 50, dont 25 lectures ; 2 écrites à la main ; 1 exclue |
| `yuman` | Description de l'éditeur, non recopiée (adresse et empreinte) | clé d'API en `Bearer` | 152, dont 92 lectures ; 1 écrite à la main ; aucune exclue |
| `synchroteam` | Description écrite par Lyxal d'après la documentation publique (`specs/synchroteam/`) | domaine du compte et clé d'API (`basic`) | 107, dont 48 lectures ; 1 écrite à la main ; aucune exclue |
| `dashdoc` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton d'API (`Token …`) ; environnement `production` (défaut) ou `sandbox` | 169, dont 52 lectures ; 7 exclues |
| `mapotempo` | Swagger 2.0 de l'éditeur, non recopiée (adresse et empreinte) | clé personnelle, posée telle quelle dans `Authorization` | 182, dont 74 lectures ; 29 exclues |
| `samsara` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton d'API en `Bearer`, ou OAuth 2.0 par code ; région `eu`, `ca` ou `us` | 268, dont 157 lectures ; 3 écrites à la main ; 184 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `kizeo_forms` : le jeton ne se crée pas à l'écran ; un administrateur le demande au support de Kizeo. Créer un
  utilisateur se fait dans Kizeo Forms : l'API exige son mot de passe.
* `yuman` : 100 fiches au plus par page ; l'offre du client fixe un quota par seconde, par minute et par jour.
* `synchroteam` : une même opération crée ou modifie une fiche, selon que son identifiant est connu
  (`customer_upsert`, `job_upsert`…). `user_update` ne crée personne : il faudrait un mot de passe. L'exemple de la
  documentation montre 15 000 appels par jour.
* `dashdoc` : l'API est un module payant. Le client choisit la clé en lecture seule ou en lecture et écriture.
* `mapotempo` : la clé est celle d'une personne ; ce qu'elle voit, la connexion le voit. Un identifiant se remplace
  par `ref:<référence du client>`.
* `samsara` : région du compte à choisir (`eu`, `ca` ou `us`), jamais devinée.

**Aucun de ces services n'offre de clé d'idempotence.** Une écriture d'issue inconnue n'est jamais rejouée : relire
avant de recommencer. Synchroteam (`my_id`) et Mapotempo (`ref`) gardent une référence du client, utile pour retrouver
la fiche.

**Écritures sensibles.** Suppressions et annulations ; envoi d'un message et transferts (Synchroteam), paiement
(Yuman), effacement d'une tournée envoyée à un boîtier (Mapotempo), commande d'une sortie d'équipement, statut
d'activité d'un chauffeur et réglages de conformité (Samsara) ; listées dans le `coverage.md` de chaque connecteur.

**Compte de la connexion.** L'utilisateur du jeton pour `kizeo_forms`, l'organisation pour `samsara`, sans adresse
électronique. Les quatre autres n'ont pas d'opération qui dise à qui appartient la clé : la connexion porte le nom que
son auteur lui donne.

**Déclencheurs.** Les interrogations passent toutes les 5 minutes, repartent du curseur et ne signalent rien au premier
passage.

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `kizeo_forms` | `form_data_polled` | saisies nouvelles ou modifiées d'un formulaire ; l'événement ne porte jamais les réponses, à relire par `form_data_get` |
| `yuman` | `workorders_polled` | interventions nouvelles ou modifiées |
| `synchroteam` | `jobs_polled` | interventions nouvelles ou modifiées |
| `dashdoc` | `events` | alerte vérifiée par le secret choisi par le client, dans l'en-tête `Authorization` ; le corps n'est pas signé |
| `samsara` | `routes_polled`, `form_submissions_polled` | itinéraires ; formulaires remplis par les chauffeurs |
| `mapotempo` | aucun | alertes réservées à l'éditeur ; aucune liste triée par date de modification |

| Connecteur | Opérations exclues |
| :--- | :--- |
| `kizeo_forms` | création d'un utilisateur (mot de passe exigé) |
| `dashdoc` | dépréciées, code d'invitation d'un chauffeur, envoi de fichier en plusieurs parties, document servi par une redirection |
| `mapotempo` | réservées à un administrateur de l'éditeur, imports FTP, import par adresse signée |
| `samsara` | versions d'essai et d'aperçu, anciennes versions, jeton et codes de connexion d'un chauffeur, création d'un chauffeur (mot de passe), alertes (clé rendue), lien public de suivi, fichiers servis par une adresse signée |

**Comparaison avec des projets ouverts.** Kizeo Forms : Activepieces crée des alertes par l'API v4, sans aucune vérification de
l'expéditeur ; Pipedream lit les saisies non lues. Ici la date de modification sert de repère, sans rien changer chez le
client. Samsara : Nango a les mêmes chemins OAuth et la même identification de
l'application, avec une adresse choisie selon la région. Yuman, Synchroteam, Dashdoc et
Mapotempo n'y sont pas : seule la documentation de l'éditeur fait foi.

**Non confirmé sans compte réel** :

* Kizeo Forms et Synchroteam : toute la description, écrite d'après une documentation parfois contradictoire ;
* Kizeo Forms : fuseau des dates de modification ; forme exacte des listes ;
* Yuman : fuseau du filtre par jour. Le site annonce des alertes que la documentation ne décrit pas ;
* Synchroteam : annulation d'une facture ou d'un devis (`POST` dans tous les exemples, `DELETE` dans le texte) ; format des
  dates rendues ;
* Dashdoc : forme de l'alerte reçue ; débit du bac à sable ;
* Mapotempo : adresse de l'API d'un compte ouvert depuis que le produit est vendu par Woop ;
* Samsara : portées OAuth ; renouvellement du jeton.

**Essais.** Cas rejoués (`recorded_cases_lot_p6`), un fichier SurrealQL par connecteur ; compte extérieur de `samsara`
après l'accord (`tests/it/environments.rs`).

## Décisions prises au lot P6, absentes du plan (validées par le CTO le 2026-12-30, délégation)

| Sujet | Décision |
| :--- | :--- |
| Kizeo Forms, Synchroteam | Description écrite par Lyxal : leurs documentations ne se lisent pas par le générateur |
| Kizeo Forms | API v3, la seule documentée en entier ; réponses du formulaire absentes de l'événement |
| Yuman, Mapotempo | Description lue telle que l'éditeur la publie ; le générateur corrige sa forme (`CONNECTORS.md` §11) |
| Mapotempo | Opérations de l'administrateur de plateforme écartées |
| Samsara | Versions stables seulement ; région choisie par la personne (Europe, Canada, États-Unis) |
| Samsara, alertes | Interrogation : la forme de signature (`v1:horodatage:corps`, clé en Base64) n'est pas admise |
| Dashdoc, alertes | Jeton comparé, seul contrôle offert |

## Connecteurs du lot P4 : comptabilité et facturation

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins. Aucun compte créé, aucune
API appelée avec des identifiants : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `chift` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | clé d'API en trois parties, échangée contre un jeton de 30 minutes (`session`) ; test ou production selon la clé | 237, dont 159 lectures ; 11 exclues |
| `xero` | 5 descriptions OpenAPI de l'éditeur, recopiées compressées (`specs/xero/`) | OAuth 2.0 par code ; `xero_tenant_id` à chaque appel | 256, dont 148 lectures ; 3 écrites à la main ; 22 exclues |
| `sage_accounting` | Fragments OpenAPI des pages de l'éditeur réunis, non recopiés (adresse et empreinte) | OAuth 2.0 par code avec PKCE ; `x_business` choisit l'entreprise | 286, dont 167 lectures ; 3 écrites à la main ; aucune exclue |
| `sage_active` | Écrit à la main d'après la documentation GraphQL publique | OAuth 2.0 par code et clé d'abonnement (`subscription_key`) ; région `fr`, `es` ou `de` ; `organization_id` à chaque appel | 202, dont 134 lectures |
| `myunisoft` | Description écrite par Lyxal d'après la documentation publique (`specs/myunisoft/`) | clé de dossier ou de cabinet, ou connexion d'un compte de cabinet (`session`) ; clé secrète de partenaire dans les deux cas | 153, dont 101 lectures ; 2 écrites à la main ; 25 exclues |
| `vosfactures` | Description écrite par Lyxal d'après la documentation publique (`specs/vosfactures/`) | code API en `Bearer` ; nom du compte dans l'adresse | 64, dont 28 lectures ; 2 écrites à la main ; 9 exclues |

**À savoir avant de proposer un connecteur à un client.**

* `sage_accounting` : l'autorisation de Sage n'accepte que le Canada, le Royaume-Uni et l'Irlande. **Une
  entreprise française prend `sage_active`.** Sage 50 et Sage 100 n'ont pas d'API web publique ; Chift y mène.
* `chift` et `myunisoft` demandent un partenariat de l'éditeur Lyxal avec le service.
* `xero` : cinq organisations reliées au plus et 1 000 appels par jour et par organisation avant une offre
  payante de Xero.

**Documents comptables : écrire deux fois.** Une écriture d'issue inconnue n'est jamais rejouée.

| Service | Protection |
| :--- | :--- |
| `chift` | en-tête `x-chift-client-requestid` |
| `xero` | en-tête `Idempotency-Key` |
| `sage_accounting` | entrée `idempotency_id` des créations, gardée 7 jours par Sage |
| `vosfactures` | aucune clé ; `oid` avec `oid_unique` refuse deux documents pour la même commande |
| `myunisoft` | aucune clé ; `entry_origin_partner_id`, unique, permet de retrouver l'écriture (`entry_origin_get`) |
| `sage_active` | aucune : relire la liste avant de recommencer |

**Écritures sensibles.** Créations et validations de documents, comptabilisation, clôture, lettrage, paiements,
envois de courriels et suppressions ; listées dans le `coverage.md` de chaque connecteur. `sage_active` n'a pas de
`coverage.md` (rien n'est généré) ; ses 40 écritures sensibles :

* suppressions : `accounting_account`, `accounting_entry`, `journal_type`, `fixed_asset`, `customer`, `supplier`,
  `employee`, `business_area`, `payment_mean`, `payment_term`, `product`, `sales_quote`, `sales_order`,
  `sales_delivery_note`, `sales_invoice`, `purchase_invoice`, `remittance` (suffixe `_delete`) ;
* comptabilité : `accounting_entry_create`, `accounting_entry_create_by_code`, `accounting_exercise_create` ;
* banque : `bank_movement_reconcile`, `bank_movement_unreconcile`, `sepa_payment_batch_create`,
  `sepa_collection_batch_create`, `remittance_update`, `sepa_file_generate` ;
* ventes : `sales_invoice_create`, `_close`, `_post` et `_retry_submission`, `credit_note_generate`,
  `sales_open_item_settle`, `sales_receipt_create`, `sales_document_email`, `reminder_email_send` ;
* achats : `purchase_invoice_create`, `_accept`, `_refuse` et `_post`, `purchase_open_item_settle`.

**Compte de la connexion.** `xero` : la première organisation reliée ; `sage_accounting` et
`sage_active` : la personne connectée ; `vosfactures` : le département principal ; `myunisoft` : la portée de la clé
(ce premier appel l'active). `chift` n'a aucune adresse documentée : l'essai lit les types d'alerte
(`webhook_type_list`), sans nom de compte.

**Déclencheurs.**

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `chift`, `xero`, `myunisoft` | `events` | alerte signée (HMAC-SHA256), vérifiée ; le secret se copie de l'espace du service |
| `myunisoft` | `entries_polled` | interrogation toutes les 15 minutes ; écritures enregistrées depuis le dernier passage ; une écriture modifiée n'est pas signalée |
| `sage_accounting` | `documents_polled` | interrogation toutes les 5 minutes ; une ressource au choix parmi douze, nouvelle ou modifiée |
| `sage_active` | `records_polled` | interrogation toutes les 5 minutes ; une ressource au choix parmi dix, nouvelle ou modifiée |
| `vosfactures` | `documents_polled` | interrogation toutes les 5 minutes ; documents nouveaux ou modifiés, de vente ou d'achat ; les alertes du service ne sont pas signées |

Xero vérifie une adresse en envoyant un lot vide signé : Lyxal répond `200` et ne range rien.

| Connecteur | Opérations exclues |
| :--- | :--- |
| `chift` | dépréciées, demande de jeton, création et modification d'alerte (secret en entrée), programme à installer |
| `xero` | 22 dépôts de pièce jointe en corps binaire brut ; paie, relevés bancaires et finance ne sont pas repris (autres pays ou partenaires choisis) |
| `sage_active` | création d'entreprise, dépôt de fichier, adresses temporaires de téléchargement et d'aperçu, doublons de lecture |
| `myunisoft` | fichiers en corps binaire brut ou en plusieurs parties, mots de passe, alertes (adresse et secret en entrée), jetons d'une personne, modification au chemin ambigu, paramètres comptables mal décrits |
| `vosfactures` | comptes et connexion (mot de passe ou code API), suppression du compte, pièces jointes par adresse signée, création et modification d'alerte (code en entrée) |

**Comparaison avec des projets ouverts** (n8n, Activepieces, Pipedream, Airbyte, Nango ; faits seulement) :

| Connecteur | Ce qui a changé ou été confirmé |
| :--- | :--- |
| `xero` | Nango, Pipedream : mêmes adresses et même en-tête `xero-tenant-id` ; Airbyte : pages de 1 000, `If-Modified-Since`, reprise après un `429`. La connexion d'application de Nango n'est pas reprise : Xero ne l'offre pas en France |
| `sage_accounting` | Nango : mêmes adresses, même paramètre `filter=apiv3.1` ; module vide chez Pipedream |
| `chift` | Airbyte en lit une partie, en lecture seule |
| `vosfactures` | Module vide chez Pipedream |
| `myunisoft`, `sage_active` | Absents de ces projets : la documentation fait foi seule |

**Non confirmé sans compte réel** :

* Chift : débit (non publié, 5 appels par seconde retenus) ; signature des alertes ;
* Xero : dépôt d'un fichier en plusieurs parties ; alerte dont `events` vaut `null` (refusée) ;
* Sage Accounting : champ `updated_at` et ordre des listes de l'interrogation (un ordre non suivi est reconnu : la lecture se fait
  alors par numéro de page) ;
* Sage Active : tri et filtre sur la date de modification, corps des mises à jour, nom d'un type d'entrée
  (`ThirdPartyIdentificationDtoInput` dans un exemple, `thirdPartyIdentificationGLDtoInput` dans un tableau),
  reconnexion mensuelle (renouvellement limité à 30 jours) ;
* MyUnisoft : hôte de l'appel de connexion, durée du jeton, taille des exports, unité des dates, rôle de
  `society-id` selon la clé ;
* VosFactures : débit (non publié, 2 appels par seconde retenus), listes sans pagination documentée.

**Essais.** Cas rejoués (`recorded_cases_lot_p4`), un fichier SurrealQL par connecteur, qui éprouve chaque
fonction écrite à la main ; signature des alertes de Xero et de MyUnisoft (`tests/it/webhook_forms.rs`) ; compte
extérieur et en-têtes joints (`tests/it/environments.rs`).

## Décisions prises au lot P4, absentes du plan (validées par le CTO le 2026-12-30, délégation)

| Sujet | Décision |
| :--- | :--- |
| Lot d'alertes vide | Un lot vide signé, au pointeur déclaré, répond `200` sans rien ranger. Avant, il était refusé, et Xero n'aurait jamais accepté l'adresse. Seul changement du Rust d'exécution |
| Xero, portées | Portées fines seulement, les seules offertes aux applications créées depuis le 2 mars 2026 |
| Sage Accounting | Livré bien que fermé à la France : utile aux filiales britanniques, irlandaises et canadiennes |
| Sage Active | Écrit à la main d'après la documentation : le fichier du schéma est refusé à notre outil (`403`), sans contournement. `sales_document_email` compte comme une écriture alors que Sage l'offre en lecture : elle envoie un courriel |
| Sage Active, clé d'abonnement | Rangée avec le secret de l'application dans `lyxal_secrets`, jointe au jeton par le mécanisme du lot M2 |
| MyUnisoft | Alertes à créer hors du connecteur, car leur création demande un secret en entrée ; interrogation offerte à côté |
| VosFactures | Interrogation à la place d'alertes non signées |
| Chift | Les liens d'activation d'un client sont rendus : c'est leur seul usage (exception motivée dans `generate.toml`) |

## Connecteurs du lot P3 : encaissement

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins. Aucun compte créé, aucune
API appelée avec une clé : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `gocardless` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton d'accès en `Bearer`, ou OAuth 2.0 par code ; `environment` `production` ou `sandbox` | 119, dont 58 lectures ; `creditor_whoami` écrit à la main ; 21 exclues |
| `mollie` | Blocs OpenAPI de la référence, non recopiés (empreinte) | clé d'API d'un profil ou jeton d'accès en `Bearer`, ou OAuth 2.0 par code | 155, dont 93 lectures ; deux « qui suis-je » écrits à la main ; 16 exclues |
| `paypal` | 12 descriptions OpenAPI 3.2 servies par l'éditeur, non recopiées (adresses et empreinte) | identifiants d'une application (`client_credentials`) ; `environment` `production` ou `sandbox` | 137, dont 49 lectures ; `transaction_changes` écrite à la main ; 3 exclues |
| `payplug` | Description écrite par Lyxal d'après la référence publique (`specs/payplug/`) | clé d'API en `Bearer`, de test ou réelle | 16, dont 8 lectures ; 5 écrites à la main ; 2 exclues |
| `stancer` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | clé d'API en `Basic`, de test ou réelle | 66, dont 38 lectures ; `payment_changes` écrite à la main ; 13 exclues |
| `square` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | jeton d'accès en `Bearer`, ou OAuth 2.0 par code ; `environment` `production` ou `sandbox` | 294, dont 138 lectures ; `merchant_whoami` écrit à la main ; 39 exclues, dont 24 dépréciées |

**Aucune donnée de carte.** Ni numéro, ni code, ni jeton de carte ou de portefeuille (Apple Pay, Google Pay) ne
passe par Lyxal, en entrée ou en sortie. Le client paie sur la page du service ; on peut aussi débiter un moyen
déjà enregistré chez lui, désigné par son identifiant (`card_…` chez PayPlug, `vault_id` chez PayPal). Square
n'accepte qu'un paiement noté à la main (`CASH`, `EXTERNAL`) ou un moyen enregistré (`ccof:`, `gftc:`,
`bact:`) ; un jeton à usage unique tiré par sa page de paiement est refusé avant l'envoi.

**Montants.** Chaque service a sa forme, jamais convertie : l'entrée garde celle de la documentation.

| Service | 12,50 € s'écrit |
| :--- | :--- |
| `gocardless`, `payplug`, `stancer`, `square` | `1250` (entier, plus petite unité de la monnaie) |
| `mollie`, `paypal` | `"12.50"` (texte) ; le nombre de décimales dépend de la monnaie |

**Payer deux fois.** Une écriture d'issue inconnue n'est jamais rejouée. La clé d'idempotence, donnée par
l'appelant ou tirée par Lyxal, est la même à chaque essai :

| Service | Clé |
| :--- | :--- |
| `gocardless` | en-tête `Idempotency-Key` sur les créations |
| `mollie` | en-tête `Idempotency-Key`, gardée 1 heure |
| `stancer` | en-tête `Idempotency-Key`, gardée 24 heures |
| `paypal` | en-tête `PayPal-Request-Id`, là où la description le déclare |
| `square` | champ `idempotency_key` du corps, donné par l'appelant |
| `payplug` | aucune documentée : relire la liste des paiements avant de recommencer |

**Compte de la connexion.** `gocardless` : le créancier ; `mollie` : l'organisation (et le profil d'une clé) ;
`square` : le commerçant. Aucune adresse documentée chez les trois autres : l'essai de connexion fait une
lecture sans effet (`service_check`, ou `webhook_list` pour PayPal) et n'affiche pas de nom de compte.

**Déclencheurs.**

| Connecteur | Déclencheur | Forme |
| :--- | :--- | :--- |
| `gocardless`, `mollie`, `square` | `events` | alerte signée (HMAC-SHA256), vérifiée ; le secret se copie de l'espace du service |
| `paypal` | `transactions_polled` | interrogation toutes les 15 minutes, par fenêtres d'un jour closes trois heures plus tôt (délai annoncé par PayPal) ; demande « Transaction search » dans l'application |
| `payplug` | `payments_polled` | interrogation toutes les 5 minutes ; paiements réussis depuis le curseur ; la liste est relue jusqu'à 15 jours avant ce curseur, donc sans perte après une interruption |
| `stancer` | `payments_polled` | interrogation toutes les 5 minutes ; paiements nouveaux |

`transactions_polled` ne rend ni nom, ni adresse, ni courriel du payeur ; un changement d'état ultérieur
n'est pas signalé.

| Connecteur | Opérations exclues |
| :--- | :--- |
| `gocardless` | virements sortants (requête signée exigée), coordonnées bancaires chiffrées, fichiers à adresse signée, parcours réservé aux agréés, simulateur, dépréciées |
| `mollie` | comptes professionnels et virements (requête signée exigée), rapports à adresse signée, codes d'appairage, session Apple Pay, dépôt de fichier, création d'alerte (rend un secret) |
| `paypal` | adresse de rappel du marchand, ses certificats, vérification d'une alerte |
| `payplug` | relevés comptables (adresse de téléchargement sans authentification) |
| `stancer` | création d'une carte, création d'alerte (rend un secret), IBAN d'essai, dépréciées |
| `square` | carte cadeau par numéro ou jeton, compte bancaire par jeton, codes de terminal, clés de signature, envois de fichiers, dépréciées |

**Écritures sensibles.** Nommées dans `coverage.md` : paiements, captures, remboursements, prélèvements,
virements, mandats, abonnements, annulations et suppressions.

**Comparaison avec des projets ouverts** (n8n, Activepieces, Pipedream, Airbyte, Nango ; faits seulement) :

| Connecteur | Ce qui a changé ou été confirmé |
| :--- | :--- |
| `gocardless` | Airbyte : même hôte de bac à sable, même en-tête de version, même suite `meta.cursors.after`, 500 fiches par page |
| `mollie` | Nango : OAuth sans PKCE, repris ; Activepieces : montant en texte et `testmode` en paramètre, repris |
| `paypal` | n8n : mêmes hôtes, même demande de jeton ; il fait vérifier l'alerte par PayPal et saute la vérification en bac à sable : non repris. Airbyte lit les transactions par fenêtres, 500 par page : repris |
| `square` | Nango : `session=false`, sans PKCE, repris ; Activepieces : signature sur l'adresse puis le corps, reprise ; Airbyte envoie des versions d'API anciennes, nous celle de la description lue |
| `payplug`, `stancer` | Absents de ces projets : la documentation fait foi seule |

**Non confirmé sans compte réel** : GoCardless — nom rendu pour un compte à plusieurs créanciers ; Mollie —
forme des alertes de nouvelle génération ; PayPal — date de fin rendue par la recherche de transactions,
réponse à un litige sans pièce jointe, opérations ouvertes au compte ; PayPlug — toute la description, ordre de
la liste et champs `created_at`, `is_paid` et `paid_at` de ses lignes ; Stancer — forme de `created` ; Square —
échange du code en formulaire (la documentation montre du JSON) et renouvellement, fait après un `401`.

**Essais.** Cas rejoués (`recorded_cases_lot_p3`) et un fichier SurrealQL par connecteur, qui éprouve les
fonctions écrites à la main, dont les curseurs des trois interrogations.

## Décisions prises au lot P3, absentes du plan (validées par le CTO le 2026-12-30, délégation)

| Sujet | Décision |
| :--- | :--- |
| Moyens de paiement | Aucune donnée de carte ni jeton à usage unique, même quand le service l'accepte |
| Mollie | Une clé de test et une clé réelle parlent au même hôte : pas d'étiquette d'environnement ; `testmode` en entrée avec un jeton d'accès |
| Square, version | En-tête `Square-Version` fixé à celle de la description lue (`2026-12-16`) |
| PayPal, alertes | Non reçues : la signature demande une vérification que le format n'offre pas ; interrogation à la place |
| PayPal, transactions | Fenêtres closes seulement : aucune transaction oubliée, au prix de trois heures de retard |
| PayPlug, Stancer | Interrogation à la place d'alertes non signées (PayPlug) ou à clé en hexadécimal (Stancer) |
| PayPlug | Description écrite ; version d'API `2019-08-06` fixée ; relevés non repris |
| Microsoft, extensions ouvertes | Contrôle des 14 corps libres du connecteur `microsoft` : 13 écritures d'extensions ont désormais des entrées déclarées (`extension_name`, `data`) ; un membre réservé (`id`, `extensionName`, nom à `@`) ou un objet imbriqué est refusé avant tout envoi. Le corps des colonnes d'un élément de liste SharePoint reste libre : leurs noms dépendent de chaque liste |
| Générateur | OpenAPI 3.2 lu (ses formes nouvelles sont refusées, jamais ignorées) ; entier borné et type déclaré par réglage ; propriété obligatoire remplacée par une entrée ajoutée |

## Connecteurs du lot P2 : vente, téléphonie et messagerie

Six connecteurs, en version `0.1.0`, un cas enregistré par opération au moins. Aucun compte créé, aucune
API appelée avec une clé : essais réels à l'étape finale.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `salesforce` | Écrit à la main d'après la documentation de l'API REST (v67.0) | OAuth 2.0 par code avec PKCE ; `environment` `production` ou `sandbox` ; adresse de l'entreprise rendue avec le jeton | 35, dont 23 lectures : fiches, requête SOQL, recherche, vues, approbations, règles, fichiers |
| `aircall` | Description écrite par Lyxal d'après la référence publique (`specs/aircall/`) | clé d'API en `Basic`, ou OAuth 2.0 par code | 131, dont 60 lectures ; `account_whoami` écrit à la main |
| `crisp` | Description écrite par Lyxal d'après la référence de l'API v1 (`specs/crisp/`) | jeton d'un site (« Website Token ») en `Basic` ; `website_id` en étiquette d'adresse | 117, dont 62 lectures |
| `nocrm` | Description écrite par Lyxal d'après la référence publique (`specs/nocrm/`) | clé d'API en en-tête `X-API-KEY` ; `subdomain` en étiquette d'adresse | 72, dont 29 lectures |
| `folk` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | clé d'API en `Bearer` | 90, dont 40 lectures ; 18 exclues |
| `close` | OpenAPI de l'éditeur, non recopiée (adresse et empreinte) | clé d'API en `Basic`, ou OAuth 2.0 par code | 259, dont 145 lectures ; 11 écrites à la main (corps à champs personnalisés) ; 49 exclues |

**Une écriture n'atteint que la fiche nommée.** Une valeur saisie peut désigner une autre fiche. Chaque
corps libre est donc contrôlé en profondeur, et une valeur refusée arrête l'appel avant tout envoi
(`CONNECT_REQUEST_INVALID`) :

* **Salesforce** : l'objet écrit est d'une liste fermée (fiches de vente, de service, de catalogue, notes et
  fichiers) ou un objet propre à l'entreprise (`…__c`). Un champ n'a qu'une valeur simple : ni liste, ni
  fiche imbriquée (`records`), ni `attributes`. Seule exception : désigner une fiche liée par **un**
  identifiant externe. La suppression par lot n'est pas offerte : elle ne nomme pas l'objet touché.
* **Close** : un contact donné avec un `id` dans une piste modifierait un autre contact. Seuls les champs
  documentés passent, et l'`id` est refusé. Les champs personnalisés (`custom.…`) n'ont que des valeurs
  simples. Les 44 opérations dont Close ne décrit pas le corps (« Any type ») ne sont pas reprises :
  rôles, actions en masse, séquences, modèles, définition des champs.
* **folk** et **noCRM.io** : leurs champs libres ne font que citer une autre fiche (`id`, adresse) ou remplir
  la ligne nommée ; aucun ne modifie une autre fiche.

**Requête SOQL de Salesforce.** La personne écrit la requête (8 à 6 000 caractères). Elle ne peut que lire :
`SELECT` seulement, sans `FOR UPDATE`, `FOR VIEW`, `FOR REFERENCE` ni `UPDATE`. Un nom qui porte un secret
(jeton, mot de passe, clé, code, carte, lien public ou signé…) est refusé **partout dans le texte** : champs,
relations, sous-requêtes, filtre et tri. `FIELDS()` est refusé : il rendrait ces champs sans les nommer. Même
contrôle sur les noms d'objets et de champs des autres lectures.

**Adresse de l'entreprise (Salesforce).** Le point de jeton rend `instance_url`. Lyxal n'en garde que le
début, contrôlé, et refuse tout autre domaine que `my.salesforce.com` avant de ranger le jeton
(`{instance.*}`, `CONNECTORS.md` §3.1).

**Listes.** Close et noCRM.io : par rang ; folk, Aircall et Salesforce : adresse ou jeton de la page suivante.
Crisp met le numéro de page dans le chemin : l'appelant le donne. Aircall ne rend jamais plus de 10 000
éléments d'une même recherche : au-delà, réduire la période.

**Refus rendus dans un succès.** Salesforce : écritures par lot en tout ou rien (`allOrNone`), refus lu dans la
première réponse ; `300` d'un identifiant externe porté par plusieurs fiches lu comme un refus. Aircall :
un contact par appel dans une campagne, pour lire son refus.

| Connecteur | Retirés des réponses | Opérations exclues |
| :--- | :--- | :--- |
| `salesforce` | noms à secret, refusés dès la demande et retirés à la lecture | mots de passe, utilisateurs et droits, code, connexions, liens publics, journaux, requêtes composées, chargement en masse |
| `aircall` | enregistrement, messagerie vocale et leurs liens courts, pièces jointes, jetons, adresses de rappel | création de webhook, transcription en direct, exports, adresses de médias |
| `crisp` | identifiant et clé des sessions d'agent, mot de passe et secret du centre d'aide | jetons de session, clés, navigation et appels en direct, dépôt signé, abonnement |
| `nocrm` | adresses des pièces jointes, adresse des webhooks, signature des événements | jeton d'une personne, routes des partenaires, création de webhook, carte de visite |
| `folk` | secret de signature, adresse des webhooks | création de webhook, traitements par lot, opérations dépréciées |
| `close` | enregistrements d'appels, liens de réunion, adresses des pièces jointes, clé de signature, réglages IMAP et SMTP | création de webhook, exports, dépôt de fichiers, corps non décrits |

**Écritures sensibles.** Nommées dans `coverage.md` : suppressions, envois (message, courriel, SMS, campagne),
appels, membres. Pour `salesforce`, écrit à la main : suppressions, approbations et déclenchement
des règles. Aucune n'est rejouée, sauf chez folk, qui offre `Idempotency-Key`.

**Déclencheurs.** `folk` (norme « Standard Webhooks ») et `aircall` (jeton recopié dans l'alerte). Les autres
manquent d'une signature que le format sache vérifier (« Signalé » au plan §17.46) ; Salesforce n'envoie que
du SOAP.

**Comparaison avec des projets ouverts** (n8n, Activepieces, Pipedream, Airbyte, Nango ; faits seulement) :

| Connecteur | Ce qui a changé ou été confirmé |
| :--- | :--- |
| `salesforce` | n8n choisit l'hôte de connexion selon l'environnement : repris ; il demande `full`, nous `api` seulement, et son SOQL n'est pas contrôlé ; Activepieces utilise PKCE : repris |
| `aircall` | Airbyte et Nango suivent l'adresse de la page suivante : repris ; Airbyte découpe par date à cause des 10 000 éléments |
| `crisp` | Activepieces envoie `X-Crisp-Tier: plugin` avec un jeton d'extension ; nous `website`, qu'une personne crée seule |
| `nocrm` | Pipedream et Airbyte : même clé, mêmes listes par rang |
| `folk` | Activepieces : clé d'idempotence, et attente lue dans l'erreur `429` ; Nango essaie la même adresse de compte |
| `close` | Activepieces et Airbyte : même clé en `Basic`, même rang ; Airbyte demande 1 000 fiches, au-delà du maximum documenté (200) |

**Non confirmé sans compte réel** : Salesforce — domaines des offres d'essai (`develop.my…`), forme de
l'adresse de compte, création de l'application ; Aircall — forme de l'échange du code, offre qui ouvre l'API ;
Crisp — chemins encodés du centre d'aide, durée des adresses de fichiers d'une conversation ; noCRM.io — corps
d'une suppression (retrait d'un membre d'équipe) ; folk — offre qui ouvre l'API ; Close — portées de
l'application OAuth.

**Essais.** Cas rejoués (`recorded_cases_lot_p2`), un fichier SurrealQL par connecteur (dont « une écriture
n'atteint que la fiche nommée »), `tests/it/environments.rs` (parcours OAuth de Salesforce en production et en
bac à sable, adresse d'un autre domaine refusée).

## Décisions prises au lot P2, absentes du plan (validées par le CTO le 2026-12-30, délégation)

| Sujet | Décision |
| :--- | :--- |
| Format, `{nom.*}` | Début d'hôte tiré d'une adresse rendue par le point de jeton : Salesforce ne rend pas l'adresse autrement. Source `token` seulement, un à trois labels, suffixe fixe |
| Générateur, dates | Une entrée décrite « date ou date et heure » accepte les deux formes ; elle refusait la date seule |
| CI, règles d'entrée | `test_lyxal_modules.py` fait lire par `lyxal_core` chaque règle d'entrée de chaque connecteur : une règle mal écrite ou un motif que SurrealDB ne compile pas n'était vu que par Rust (30 secondes) ; le contrôle a corrigé `pis_request_to_pay_create` de `fintecture` |
| Salesforce, SOQL | Offert, en lecture seule, noms à secret refusés partout ; le texte n'est jamais réécrit |
| Salesforce, écritures | Liste fermée d'objets et objets `…__c`, valeurs simples, lots en tout ou rien, pas de suppression par lot |
| Close | Corps décrits seulement ; 11 opérations écrites à la main pour les champs personnalisés |
| Crisp | Jeton de site seulement ; page donnée par l'appelant |
| Aircall | Un contact par appel dans une campagne |
| noCRM.io | Une suppression à la fois ; routes des partenaires et jeton d'une personne non repris |

## Connecteurs du lot P1 : logiciels à l'adresse saisie

Sept connecteurs pour des portails et des logiciels que chacun installe chez soi. La personne saisit
l'adresse (`base_url`) à la connexion ; `destination: "user_chosen"` n'accepte que les hôtes permis
par l'installation (`http_allowed_hosts`), en HTTPS, jamais un réseau interne ni un certificat que
les autorités publiques ne reconnaissent pas. Versions `0.1.0`, un cas enregistré par opération.

| Connecteur | Source | Moyens | Opérations |
| :--- | :--- | :--- | :--- |
| `opendatasoft` | Description de l'API Explore v2.1 servie par les portails, non recopiée (adresse et empreinte) | aucun, ou clé facultative (`Apikey`) | 7 lectures : jeux de données, facettes, enregistrements, pièces jointes ; 9 exclues (exports de fichiers entiers) |
| `data_fair` | Description de l'API servie par les instances, non recopiée | aucun, ou clé (`x-apiKey`) | 17 lectures : jeux de données, lignes, valeurs, calculs ; 62 exclues (écritures, administration, fichiers entiers) |
| `odoo` | Écrit à la main d'après la documentation de l'API JSON-2 (version 19 et suivantes) | clé d'API en `Bearer` ; base de données facultative (`X-Odoo-Database`) | 15 : fiches de modèles d'une liste fermée (lister, lire, compter, créer, modifier, supprimer), champs d'un modèle, confirmation et annulation d'un devis, validation d'une facture, opportunité gagnée |
| `prestashop` | Description écrite par Lyxal d'après la documentation de l'Admin API 9 (`specs/prestashop/`), webservice écrit à la main | accès `client_credentials` propre à la connexion (Admin API) ; clé du webservice en `Basic` | 47 : 44 générées (produits, déclinaisons, catégories, marques, fournisseurs, clients, adresses, réglages), « qui suis-je » de l'accès, et deux lectures du webservice (commandes, paiements, livraisons, stocks…) |
| `dolibarr` | Description écrite par Lyxal d'après la documentation et les routes publiques de la version 24 (`specs/dolibarr/`) | clé d'API en en-tête `DOLAPIKEY` | 71 : 70 générées (tiers, contacts, produits, stock, devis, commandes, factures, paiements, interventions, projets, tickets, agenda, documents) et `record_list` |
| `wordpress` | Description écrite par Lyxal d'après le manuel de l'API REST `wp/v2` (`specs/wordpress/`) | identifiant et mot de passe d'application en `Basic` | 34 : articles, pages, commentaires, catégories, étiquettes, médias, personnes (lecture), recherche |
| `magento` | Description écrite par Lyxal d'après la référence 2.4.9 (`specs/magento/`) | jeton d'accès d'une intégration en `Bearer` | 41 : 40 générées (commandes, factures, expéditions, avoirs, produits, catégories, stock, clients, codes de réduction, boutiques) et `record_list` |

**Adresse à saisir.** La racine du logiciel : `https://boutique.example`, ou `https://site.example/blog`
s'il est dans un dossier. Magento demande l'adresse jusqu'à la vue de boutique :
`https://boutique.example/rest/default`, ou `/rest/all` pour écrire dans toutes les vues.

**Listes.** Aucune ne s'arrête trop tôt ni ne tourne sans fin :

* WordPress : suite lue dans l'en-tête `Link` ;
* Odoo : page dans le corps, tri complété par `id` ; une écriture ne touche que la fiche, les lignes d'un
  devis, d'un achat, d'une facture, d'un transfert ou d'une fabrication, et des liens connus (étiquettes,
  taxes, participants…). Toute autre commande sur une fiche liée est refusée, rien n'est envoyé : elle
  atteindrait un modèle interdit (mot de passe d'une personne par le `user_ids` d'un contact) ;
* PrestaShop, Dolibarr et Magento : tri complété par l'identifiant ; sans lui, deux pages peuvent
  rendre la même fiche et en sauter une autre ;
* Dolibarr rend une liste vide en `404` « No … found » selon la ressource : c'est une fin de liste ; tout
  autre `404` (module éteint) reste un refus ;
* Magento rend de nouveau la dernière page quand on demande la suivante : la fin est lue dans
  `total_count`.

**Refus rendus dans un succès.** Magento répond `false` dans un `200` quand une commande ne peut pas être
annulée : `CONNECT_REMOTE_REJECTED` (`success_code` au pointeur vide, `CONNECTORS.md` §5). La création
d'une ligne de contrat de Dolibarr, qui fait de même sans dire pourquoi, n'est pas reprise.

**Secrets jamais lus, cherchés ni écrits.** Un champ qui porte un secret est retiré des réponses
(`output.redact`) et refusé dans les filtres, le tri et les champs demandés des listes génériques, car
un filtre « commence par » le ferait deviner lettre après lettre, et un tri en donnerait l'ordre. Un
champ ajouté par une entreprise dans son Dolibarr ou son Odoo n'est reconnu que par son nom. Magento ne
rend jamais `password_hash` ni `rp_token` : sa fiche de client (`CustomerInterface`) ne les porte pas, et
ses champs libres écartent les champs système (`CustomerMetadata::getCustomAttributesMetadata`).

| Connecteur | Retirés des réponses | Opérations exclues |
| :--- | :--- | :--- |
| `odoo` | jeton de portail d'un document, code et jeton d'une personne | modèles des utilisateurs, clés et réglages techniques |
| `prestashop` | `passwd`, `secure_key`, jetons de réinitialisation | création d'un client (mot de passe reçu), employés, modules, accès d'API |
| `dolibarr` | lien de paiement en ligne, numéro de suivi d'un ticket, mots de passe et clés d'API, clé du webservice d'un fournisseur (rendue avec sa fiche) | utilisateurs, constantes, modules, webhooks |
| `wordpress` | mot de passe d'un article protégé, champs `meta` (les extensions y rangent leurs clés) | création de comptes, mots de passe d'application, réglages, extensions |
| `magento` | données de carte et de prestataire de paiement, moyen de paiement enregistré, codes des cartes cadeaux, code de protection d'une commande, clé de confirmation d'un compte, fichiers vendus | mots de passe, jetons, second facteur, paniers, paiement, intégrations, webhooks |

**Écritures sensibles** (nommées dans `coverage.md`) : publication d'articles et de pages, commentaires,
produits et stock, validation d'une facture, paiements, remboursements, clients, suppressions. Pour
`odoo`, écrit à la main : toutes. Aucune n'est rejouée. Une ligne
de Dolibarr exige son prix et son taux de TVA : l'API ne les cherche pas au catalogue et les mettrait à
zéro. `product_create` de Magento modifie, sans refus, le produit qui porte déjà ce `sku`.

**Comparaison avec des projets ouverts** (n8n, Activepieces, Pipedream, Airbyte, Nango ; faits seulement) :

| Connecteur | Ce qui a changé ou été confirmé |
| :--- | :--- |
| `opendatasoft`, `data_fair` | aucun équivalent |
| `odoo` | n8n appelle la même API JSON-2, sans ordre dans ses listes : le nôtre est toujours complété ; base de données facultative, non déduite de l'adresse |
| `prestashop` | Airbyte seul, par le webservice : même clé en `Basic`, mêmes ressources lues |
| `dolibarr` | Pipedream : dates en secondes, création rendant un identifiant nu ; Airbyte : page depuis 0, tri par date seule, que nous complétons |
| `wordpress` | n8n envoie `Cache-Control: no-cache` : repris, une extension de cache pouvant rendre une page gardée |
| `magento` | n8n s'arrête sur `total_count`, repris ; Airbyte attend une page courte et relirait la dernière page si elle est pleine |

**Non confirmé sans compte réel** : Opendatasoft et Data Fair — jeux privés par clé ; Odoo — valeur
rendue par les actions, débit, offres qui ouvrent l'API ; PrestaShop — forme des portées
demandées, routes propres à une version (stock, paniers), multiboutique ; Dolibarr — versions avant 24 ;
WordPress — extensions de sécurité qui ferment l'API ; Magento — jeton refusé si l'option « standalone
Bearer tokens » est éteinte, et droit manquant rendu en `401`, comme un jeton refusé.

**Essais.** Cas rejoués (`recorded_cases_*`), un fichier SurrealQL par connecteur, `tests/it/typed_address.rs`
(réseau interne refusé pour les sept, jeton d'application demandé à la boutique saisie) et, dans
`lyxal_outbound`, un certificat signé par lui-même : aucun octet de la requête n'est envoyé.

## Décisions prises au lot P1, absentes du plan (validées par le CTO le 2026-12-26, délégation)

| Sujet | Décision |
| :--- | :--- |
| Portails du lot C2 | Gardés : sans rien saisir, une personne trouve le BODACC ou les données de l'ADEME ; les deux connecteurs génériques servent les autres portails |
| Odoo | Écrit à la main, opérations génériques sur une liste fermée de modèles : une liste ouverte donnerait les mots de passe et les réglages |
| PrestaShop | Deux moyens, un par API ; le webservice n'est que lu, ses écritures demandant du XML |
| Dolibarr, Magento | `record_list` écrite à la main : une ressource d'une liste fermée, des filtres, une page |
| Magento, périmètre | Commandes, documents, catalogue, stock, clients et codes de réduction : ce qu'un ERP ou un transporteur échange ; Adobe Commerce hébergé par Adobe (autre connexion) et modules payants non repris |
| WordPress | Ni comptes, ni champs `meta`, ni dépôt de fichier |
| Format, `success_code` | Pointeur vide permis avec la seule valeur `true` : réponse qui n'est qu'un booléen |
| Générateur, `[paths] prefix` | Préfixe ajouté aux chemins d'une description quand l'adresse saisie est la racine du site |
| SumUp, plusieurs marchands | Plus de 25 accès : connexion refusée (`CONNECT_RESPONSE_TOO_LARGE`) plutôt qu'un compte choisi au hasard |

## Connecteurs du lot C12 a : rendez-vous, relation client, documents à signer, liens courts et enquêtes

Début du lot C12 de l'inventaire, avec Bitly et SurveyMonkey, restés du lot C10. Cinq connecteurs
**générés** puis relus, en version `0.1.0`. Aucun compte créé, aucune API appelée avec une clé : essais
réels à l'étape finale. Un cas enregistré par opération au moins, rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c12_a`) ; données et opérations jouées par `tests/connectors/<id>.test.surql`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `cal_com` | OpenAPI de la documentation ; dépôt de Cal.com sous AGPL-3.0 : **non recopiée**, adresse et empreinte notées | Clé d'API en `Bearer`, ou OAuth 2.0 par code | 106 dans 14 services, dont `user_whoami` écrit à la main (`GET /v2/me`) ; 386 exclues | 49 lectures, 57 écritures ; 16 listes par décalage ; en-tête `cal-api-version` propre à chaque opération ; déclencheur `events` |
| `attio` | OpenAPI de la documentation, **sans licence** : non recopiée, empreinte notée | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code avec PKCE | 98 dans 14 services, dont `user_whoami` écrit à la main (`GET /v2/self`) ; 11 exclues | 43 lectures, 55 écritures ; 16 listes ; déclencheur `events` |
| `pandadoc` | OpenAPI publiée par PandaDoc, licence MIT recopiée (`specs/pandadoc/`) | Clé d'API sous `API-Key {token}`, ou OAuth 2.0 par code ; région choisie à la connexion (`us`, `eu`) | 100 dans 12 services, dont `user_whoami` écrit à la main (`GET /public/v1/members/current`) ; 37 exclues | 47 lectures, 53 écritures ; 12 listes ; aucun déclencheur |
| `bitly` | OpenAPI publiée par Bitly, licence Apache 2.0 recopiée (`specs/bitly/`) | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code avec PKCE | 135 dans 10 services, dont `user_whoami` écrit à la main (`GET /user`) ; 11 exclues | 98 lectures, 37 écritures ; 4 listes ; aucun déclencheur |
| `surveymonkey` | Écrite pour Lyxal depuis la documentation publique (faits seulement : `specs/surveymonkey/`), SurveyMonkey ne publiant pas de description lisible par machine | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code ; centre de données choisi à la connexion (`us`, `eu`, `ca`) | 128 dans 14 services, dont `user_whoami` écrit à la main (`GET /users/me`) ; 17 exclues | 73 lectures, 55 écritures ; 38 listes par adresse suivante ; aucun déclencheur |

**Périmètre.** Cal.com : réservations, types de rendez-vous, horaires, créneaux, absences, équipes ; hors du
lot : organisations, clients OAuth et utilisateurs gérés, clés d'API, raccordements d'agendas et de visio,
occupation des agendas externes, liens privés, flux automatiques, mesures. Attio : objets, attributs, fiches,
listes, notes, tâches, commentaires, réunions et séquences ; hors du lot : requête SQL libre, courriels,
téléchargement et envoi de fichiers. PandaDoc : documents, modèles, destinataires, contacts, devis,
catalogue, notaires ; hors du lot : sessions de signature et d'édition, téléchargements, envois de fichiers,
clés, traitements par lot. Bitly : liens, domaines, campagnes, codes QR, pages, mesures ; hors du lot :
modifications par lot, envois groupés, images. SurveyMonkey : enquêtes, collecteurs, messages, contacts,
réponses, équipes et groupes de travail ; hors du lot : page publique de résultats, ajouts par lot, journal
des erreurs, SCIM. Raison de chaque exclusion dans `generate.toml` et `coverage.md`.

**« Qui suis-je ».** Écrit à la main pour les cinq, sans adresse électronique rendue : identifiant de la
personne (Cal.com, PandaDoc, SurveyMonkey), son nom d'utilisateur (Bitly) ou espace de travail (Attio). Un
jeton d'Attio devenu inactif est annoncé par un `200` : l'essai le refuse
(`CONNECT_REMOTE_AUTH_FAILED`).

**Refus rendus dans un `2xx`.** Toute réponse de Cal.com porte `status` : une autre valeur que `success` est
un refus (`success_code`). Les opérations à résultat par élément sont exclues : confirmation et refus par
place (Cal.com), modifications par lot (Bitly), suppression et devis par lot (PandaDoc), ajouts groupés de
contacts, de destinataires, de membres et de partages (SurveyMonkey).

**Portées OAuth.** Exactes par opération : 23 pour Cal.com, celles de la description pour Attio, celles du
texte de chaque point pour SurveyMonkey (21), `read` et `write` pour PandaDoc ; Bitly n'en a pas. Aucune portée qu'aucune
opération n'exige n'est proposée. Dix opérations d'Attio sur les attributs n'en documentent pas.

**Secrets.** Retirés des réponses, jamais saisis, ou opérations exclues :

* Cal.com : secret, adresse et en-têtes d'un webhook, liens de réunion (`meetingUrl`, `location`, `link`,
  `appLink`, `metadata.videoCallUrl`) et identifiants d'agendas externes retirés ; clés d'API, clients OAuth,
  liens privés, codes de vérification, jetons et enregistrements de visio, liens d'agenda, création de
  webhook exclus ;
* Attio : adresse d'un enregistrement (`video_url`) et d'un webhook retirées ; création et modification de
  webhook (secret rendu), téléchargement et envoi de fichiers exclus ;
* PandaDoc : lien d'un destinataire (`shared_link`), code d'accès, clé partagée et adresse d'un webhook, lien
  de notarisation, adresses signées des documents, des enregistrements et des champs de fichier retirés ;
  réglages de vérification d'un destinataire refusés en entrée ; sessions, téléchargements et clés exclus ;
* Bitly : secret d'application, adresses d'envoi et de rapport signées, adresse et identifiant client d'un
  webhook retirés ; création et modification de webhook exclues ;
* SurveyMonkey : mot de passe d'un collecteur, clé, lien personnel d'un destinataire (`survey_link`,
  `remove_link`), adresse de modification d'une réponse (`edit_url`), adresses de téléchargement, adresse et
  autorisation d'un webhook retirés ; mot de passe non accepté en entrée.

Laissés, avec leur raison : liens courts de Bitly et adresse publique d'un collecteur de SurveyMonkey (objet
du service) ; `bookingUid` et `seatUid` de Cal.com (désignent la réservation dans les opérations ;
l'identifiant d'une réservation ouvre aussi sa page publique) ; `web_url` d'Attio, pages d'analyse de
SurveyMonkey (connexion exigée) ; transcriptions de réunions d'Attio.

**Données personnelles.** Participants et leurs adresses (Cal.com, Attio), destinataires (PandaDoc),
répondants, leurs réponses et leur adresse IP (SurveyMonkey). La clé doit être celle d'une personne aux
droits limités.

**Effets réels.** Signalés sensibles dans `coverage.md` : suppressions ; annulation et demande de report d'une
réservation, membres d'équipe (Cal.com) ; fusion de fiches, désinscription d'une séquence, liste de blocage
(Attio) ; envoi, changement d'état et de propriétaire d'un document, destinataires remplacés, demandes de
notarisation, espaces de travail et leurs membres (PandaDoc) ; changement de destination d'un lien ou d'un code QR, domaine,
publication d'une page (Bitly) ; envoi d'invitations, remplacement d'une enquête, droits et partages
(SurveyMonkey).

**Tailles de page.** Une liste par rang ou par décalage s'arrête à la première page plus courte que la taille
demandée : une taille supérieure au maximum du service couperait la liste sans erreur. Les tailles des
connecteurs de ce lot sont bornées au maximum documenté, comme celles du lot C11 b relues à cette occasion :
`service_item_search` de Freshservice (30 rendus quoi qu'on demande : entrée retirée),
`solution_article_search` (30 au plus) et `timesheet_list` de BambooHR (200 au plus) corrigées ; Hunter,
Baserow, Tally et Fathom déjà conformes.

**Déclencheurs.** `cal_com` → `events` (webhook saisi, `X-Cal-Signature-256`, HMAC-SHA256 du corps) et
`attio` → `events` (webhook saisi, `Attio-Signature`, HMAC-SHA256 du corps). Le corps d'un webhook de Cal.com
porte les liens de réunion et l'adresse des participants, gardés dans la boîte d'arrivée. Aucun pour PandaDoc
(signature écrite dans l'adresse, non lue par la réception), Bitly (aucune signature) et SurveyMonkey
(l'adresse doit répondre à une requête `HEAD`).

**Reportés.** Instances de Cal.com hébergées par le client (adresse libre) et hôte européen
`api.cal.eu`, qui répond mais que la documentation de l'API ne nomme pas, et dont l'application change
d'adresse (`app.cal.eu` renvoie à `app.eu.cal.com`) ; envois de fichiers de PandaDoc et d'Attio ;
déclencheurs de PandaDoc et de SurveyMonkey.

**Comparaison avec des projets ouverts.** Chaque connecteur a été comparé à ses équivalents de n8n,
Activepieces, Pipedream, Airbyte et Nango (faits seulement, aucun code repris) ; en cas de désaccord, la
documentation du service tranche.

* **Corrigé** : PandaDoc a deux régions séparées (comptes, clés et applications propres), `pandadoc.com` et
  `pandadoc.eu` : choix fermé ajouté. Hôtes européens relevés chez Nango ; `app.pandadoc.eu` est aussi nommé
  par la documentation de PandaDoc, et `api.pandadoc.eu` répond sans identifiants comme l'hôte américain.
* **Confirmé par la documentation** : Attio — en-tête `Idempotency-Key`, corps `{ events: [...] }`, PKCE ;
  Cal.com — version d'en-tête de chaque opération, curseur des réservations, PKCE réservé aux clients publics ;
  Bitly — PKCE (réglage `require_oauth_pkce` d'une application dans sa description), réponse du jeton en JSON seulement sous `Accept: application/json`, que `lyxal_outbound` envoie.
* **Confirmé par ces projets** : `status: error` de Cal.com dans un `2xx` ; pages de 250 (webhooks de Cal.com),
  100 (PandaDoc), 1 000 (enquêtes) et 100 (réponses détaillées de SurveyMonkey) ; suite des listes de Bitly et de
  SurveyMonkey ; signature de SurveyMonkey et son contrôle par `HEAD` ; absence de PKCE chez SurveyMonkey.
* **Confirmé par un appel sans identifiants** : les services de Bitly désignent un lien par deux segments
  (domaine, code), et la barre oblique encodée (`%2F`) mène à la même route que la barre littérale de ces
  projets. Un lien à trois segments (`bit.ly/m/…`) n'a pas de route, dans aucune des deux écritures.
* **Relevé, non traité** : Attio écrit `Retry-After` en date HTTP, que `lyxal_outbound` ne lit pas (secondes
  seulement) ; Cal.com et SurveyMonkey annoncent leur reprise dans des en-têtes propres (`X-RateLimit-Reset`,
  `X-Ratelimit-App-Global-Minute-Reset`). Le recul exponentiel s'applique alors. Le corps d'un webhook de
  PandaDoc est un tableau à la racine.

Points **à confirmer aux essais réels** : SurveyMonkey — toute la description, portées des groupes de travail,
OAuth sur les centres européen et canadien (la documentation ne nomme que l'hôte américain, mais annonce
l'hôte de l'API dans la réponse du jeton), paramètre de portées de l'autorisation ; Bitly — PKCE
au parcours d'autorisation ; Cal.com — portées des opérations publiques ; PandaDoc — débit réel de chaque
opération, absence de PKCE, OAuth de la région européenne.

## Décisions prises au lot C12 a, absentes du plan (validées par le CTO le 2026-12-25 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Cal.com, Attio, PandaDoc, Bitly et SurveyMonkey ; aucun remplaçant |
| Description écrite | SurveyMonkey : description écrite depuis la documentation publique (chemins, noms, types, portées et valeurs admises, aucun texte repris) |
| Cal.com, licence | Description non recopiée, le dépôt étant sous AGPL-3.0 ; adresse et empreinte notées |
| Cal.com, hôte | `api.cal.com` seul ; hôte européen non documenté et instances propres non offerts |
| Cal.com, liens de réunion | Retirés des réservations ; adresses des participants laissées |
| Cal.com, identifiant de réservation | Laissé, car toutes les opérations le demandent, bien qu'il ouvre la page publique où la réservation s'annule ou se reporte |
| PKCE | Demandé pour Bitly et Attio ; non offert pour Cal.com (réservé aux clients publics), PandaDoc et SurveyMonkey (non documenté) |
| PandaDoc, région | Choix fermé `us`, `eu`, sans valeur par défaut ; `api.pandadoc.eu` connu par Nango et par un appel sans identifiants, non par la documentation |
| PandaDoc, destinataires | Lien de signature et code d'accès ni lus ni saisis |
| SurveyMonkey, centre de données | Choix fermé `us`, `eu`, `ca`, sans valeur par défaut |
| SurveyMonkey, mot de passe d'un collecteur | Ni lu ni saisi ; remplacement complet d'un collecteur exclu, car il l'effacerait |
| Opérations par lot à sort inconnu | Exclues |
| Tailles de page | Entrée bornée au maximum documenté ; Freshservice et BambooHR corrigés en gardant la version `0.1.0` |
| Générateur | `[inputs.maximums]`, `[inputs] mixed_items` et `[inputs] headers_fixed` |

## Connecteurs du lot C11 b : prospection, support interne, bases, formulaires, réunions et personnel

Suite du lot C11 de l'inventaire. Six connecteurs **générés** puis relus, en version `0.1.0`. Aucun compte
créé, aucune API appelée avec une clé : essais réels à l'étape finale. Un cas enregistré par opération au
moins, rejoué par `tests/it/execute.rs` (`recorded_cases_lot_c11_b`) ; données et opérations jouées par
`tests/connectors/<id>.test.surql`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `hunter` | Écrite pour Lyxal depuis la documentation publique (faits seulement : `specs/hunter/`), Hunter ne publiant pas de description lisible par machine | Clé d'API dans l'en-tête `x-api-key` | 90 dans 8 services, dont `user_whoami` (`GET /v2/account`) et `email_verify` écrits à la main ; 26 exclues | 44 lectures, 46 écritures ; 17 listes par rang ; erreurs lues sur `/errors/0/id` ; aucun déclencheur |
| `freshservice` | Écrite pour Lyxal depuis la documentation publique (faits seulement : `specs/freshservice/`), même raison | Clé d'API en `Basic` ; étiquette d'adresse `domain` | 166 dans 10 services, essai par `workspace_list` ; 12 exclues | 77 lectures, 89 écritures ; 46 listes (en-tête `Link`, ou numéro de page et total) ; aucun déclencheur |
| `baserow` | Extrait de l'OpenAPI de Baserow (17 opérations), licence MIT recopiée (`specs/baserow/`) | Jeton de base sous le gabarit `Token {token}` | 11 dans 2 services, essai par `table_list` ; 6 exclues | 4 lectures, 7 écritures ; barre oblique finale ; service hébergé par Baserow seulement ; aucun déclencheur |
| `tally` | OpenAPI de la documentation, licence nommée sans son texte : non recopiée, empreinte notée | Clé d'API en `Bearer` ; en-tête `tally-version` fixé | 29 dans 6 services, dont `user_whoami` écrit à la main (`GET /users/me`) ; 10 exclues | 16 lectures, 13 écritures ; 4 listes ; déclencheur `events` |
| `fathom` | OpenAPI de la documentation (fathom.ai), **sans licence** : non recopiée, empreinte notée | Clé d'API dans l'en-tête `x-api-key` | 8 dans 4 services, essai par `team_list` ; 3 exclues | 7 lectures, 1 écriture ; 5 listes par curseur ; déclencheur `events` |
| `bamboohr` | OpenAPI de la documentation, **sans licence** : non recopiée, empreinte notée | Clé d'API en `Basic` ; étiquette d'adresse `company` | 81 dans 7 services, dont cinq écrites à la main ; 320 exclues ou hors du périmètre | 46 lectures, 35 écritures ; 14 listes ; champs des fiches en liste fermée ; aucun déclencheur |

**Périmètre.** Hunter : recherche et vérification d'adresses, enrichissement, prospects, entreprises,
listes, séquences, modèles, messages ; hors du lot : clés, webhooks, journal d'usage, travaux groupés ou
différés, réglages des boîtes d'envoi. Freshservice : tickets, demandes de service, conversations,
tâches, problèmes, changements, personnes, biens, base de connaissances, réglages en lecture ; hors du lot :
administration des agents, effacements définitifs, journaux, versions, projets, contrats, achats, logiciels,
envoi de pièces jointes. Baserow : lignes, tables et colonnes que le jeton de base ouvre ; hors du lot : le
reste, qui demande la session d'une personne. Tally : formulaires, réponses, analyses, espaces ; hors du
lot : membres et invitations, création de webhook. Fathom : réunions, comptes rendus, transcriptions,
équipes ; hors du lot : téléchargements. BambooHR : personnes, absences, temps, objectifs, formations,
candidatures ; hors du lot : paie, avantages, personnes à charge, fichiers, rapports et jeux de données
libres, écriture dans un tableau quelconque. Raison de chaque exclusion dans `generate.toml`
et `coverage.md`.

**« Qui suis-je ».** Écrit à la main pour Hunter (identifiant de l'équipe, nom de la personne), Tally
(identifiant et nom) et BambooHR (domaine et nom de l'entreprise), sans adresse électronique rendue.
Fathom, Baserow et Freshservice n'offrent aucune lecture qui désigne le compte de la clé : leur essai lit
une liste et **aucun compte extérieur n'est noté**. C'est aussi pourquoi l'OAuth 2.0 de Fathom et de
Freshservice n'est pas offert.

**Refus rendus dans un `2xx`.** Hunter rend `202` tant qu'une vérification d'adresse est en cours :
`email_verify` répond `CONNECT_REMOTE_UNAVAILABLE`, à reprendre ; `222` (serveur de courrier en échec) donne
`CONNECT_REMOTE_REJECTED`. L'ajout à une séquence écarte des destinataires sans refuser :
`sequence_recipient_add` ne prend qu'**une adresse** et lit le nombre d'ajouts (`success_code`). Les
opérations à résultat par élément ou différées sans issue lisible sont exclues.

**Portées OAuth.** Aucune : les six connecteurs n'offrent qu'une clé, qui a tous les droits de son
propriétaire chez l'éditeur.

**Secrets.** Retirés des réponses, jamais saisis, ou opérations exclues :

* Hunter : clés d'API et webhooks (leur adresse porte souvent un jeton) exclus ; adresse électronique
  retirée de `account_get` ;
* Freshservice : adresses signées des pièces jointes (`attachment_url`, `canonical_url`) et des icônes
  retirées ; textes HTML (`description`, `body`, `resolution_notes_html`) retirés quand la variante en
  texte simple existe, leurs images portant des adresses signées ;
* Baserow : adresses des fichiers et de leurs vignettes retirées (publiques et sans échéance) ; mots de
  passe et envoi par adresse exclus ; jetons, vues publiques et webhooks absents ;
* Tally : `signingSecret`, `httpHeaders` et adresse d'un webhook, mot de passe d'un formulaire, adresses
  signées des fichiers et des PDF retirés ; mot de passe d'un formulaire non accepté en entrée ; création
  et modification de webhook, remises, exclues ;
* Fathom : lien de partage (`share_url`) et lien d'entrée (`meeting_url`) retirés ; téléchargements signés et
  création de webhook (rend son secret) exclus ;
* BambooHR : numéros d'identité, salaires, photographies, adresses de fichiers et prétentions salariales
  retirés ; `employee_get` et `employee_list` n'acceptent qu'une liste fermée de champs professionnels, les
  tableaux lus sont `jobInfo` et `employmentStatus` seulement ; webhooks à clé privée exclus.

Laissés, avec leur raison : `url` et `recording_playback_url` de Fathom (pages qui demandent une
connexion) ; `name` d'un fichier de Baserow (sert à désigner le fichier dans une écriture, mais permet de
reconstruire son adresse publique) ; champs libres de Freshservice et réponses de Tally, dont le contenu
est celui de l'entreprise.

**Données personnelles.** Ces connecteurs en lisent beaucoup : prospects (Hunter), paroles de réunion
(Fathom), réponses (Tally), absences, anniversaires et candidatures (BambooHR). La clé doit être celle
d'une personne aux droits limités.

**Effets réels.** Signalés sensibles dans `coverage.md` : suppressions ; envoi d'un message, démarrage et
reprise d'une séquence, ajout d'un destinataire, enrichissement (Hunter ; recherches et vérifications
consomment aussi des crédits) ; 28 écritures de Freshservice, dont les réponses envoyées ; écritures par lot
(Baserow) ; création et modification d'un formulaire (Tally) ; fiches, décisions d'absence, statut d'une
candidature (BambooHR).

**Déclencheurs.** `tally` → `events` (webhook saisi, `Tally-Signature`, HMAC-SHA256 du corps en Base64) et
`fathom` → `events` (webhook saisi, signature Svix). Un webhook de Fathom porte `share_url` et `meeting_url`,
gardés dans la boîte d'arrivée. Aucun pour Hunter et Freshservice (aucune signature documentée), Baserow
(en-têtes libres, configurés par une session) et BambooHR (signature du corps **suivi** de l'horodatage,
non composée par `hmac`).

**Reportés.** OAuth 2.0 de Fathom, de Freshservice et de BambooHR ; pièces jointes de Freshservice ;
champs personnalisés de BambooHR ; instance de Baserow hébergée par le client (adresse libre).

Points **à confirmer aux essais réels** : Hunter et Freshservice — toute la description, écrite d'après une
documentation en prose et des exemples parfois mal formés ; `403` de Hunter pour un débit dépassé, probable
(`CONNECT_REMOTE_REJECTED`, code de l'éditeur rendu) ; Freshservice — `per_page` sur certaines listes, ajouts à un
groupe qui attendent une approbation malgré un `200`, forme de `location_get` ; BambooHR — fin de la liste
des candidatures (première page vide), clé refusée plusieurs fois (accès coupé en `403`),
types des formations (le schéma déclare des nombres, l'exemple des textes, et un objet pour
`due_from_hire_date`) ; Fathom — liens éventuels
dans le compte rendu, transcriptions au-delà de la taille de réponse admise.

## Décisions prises au lot C11 b, absentes du plan (validées par le CTO le 2026-12-25 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Hunter, Freshservice, Baserow, Tally, Fathom et BambooHR ; aucun remplaçant |
| Descriptions écrites | Hunter et Freshservice : description minimale écrite depuis la documentation publique (chemins, noms, types et valeurs admises, aucun texte repris) |
| Essai sans compte extérieur | Fathom, Baserow et Freshservice : essai par une liste, aucun « qui suis-je » faute de lecture qui désigne le compte |
| Moyens | Clé seule pour les six ; OAuth 2.0 non offert sans source d'identité du compte |
| Hunter, vérification | `202` rendu comme un service indisponible à reprendre, `222` comme un refus |
| Hunter, séquences | Un destinataire par appel, lu comme un refus s'il est écarté ; envoi et démarrage offerts, sensibles |
| Freshservice, textes | Variante HTML retirée quand le texte simple existe |
| BambooHR, fiches | Liste fermée de champs professionnels et de deux tableaux ; ni paie, ni numéros d'identité, ni champs personnalisés |
| BambooHR, candidatures et absences | Offertes, avec leurs données personnelles |
| Baserow, fichiers | Adresses retirées, `name` laissé |
| Tally, mot de passe d'un formulaire | Ni lu ni saisi |
| Fathom, transcriptions | Offertes ; liens de partage et d'entrée retirés |

## Connecteurs du lot C11 a : ventes, marketing, conception, tableurs et analytique

Début du lot C11 de l'inventaire. Cinq connecteurs **générés** puis relus, en version `0.1.0`. Aucun
compte créé, aucune API appelée avec une clé : essais réels à l'étape finale. Un cas enregistré par
opération au moins, rejoué par `tests/it/execute.rs` (`recorded_cases_lot_c11_a`) ; données et
opérations jouées par `tests/connectors/<id>.test.surql`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `pipedrive` | Deux descriptions OpenAPI de la documentation (v1 et v2), **sans licence** : non recopiées, empreinte notée | Jeton d'API dans `x-api-token`, ou OAuth 2.0 par code avec PKCE ; étiquette d'adresse `company` | 262 dans 18 services, dont `user_whoami` écrit à la main (`GET /v1/users/me`) ; 117 exclues | 128 lectures, 134 écritures ; 66 listes (curseur en v2, rang en v1) ; `success: false` lu comme un refus ; déclencheur `events` |
| `klaviyo` | OpenAPI 3.0 de `klaviyo/openapi` (révision `2026-10-15`), licence MIT recopiée (`specs/klaviyo/`) | Clé privée en `Klaviyo-API-Key {clé}`, ou OAuth 2.0 par code avec PKCE | 234 dans 20 services, dont `account_whoami` écrit à la main (`GET /api/accounts`) ; 203 exclues | 128 lectures, 106 écritures ; corps JSON:API ; en-tête `revision` fixé ; 56 listes par adresse suivante ; aucun déclencheur |
| `figma` | OpenAPI de `figma/rest-api-spec`, licence MIT recopiée (`specs/figma/`) | Jeton personnel dans `X-Figma-Token`, ou OAuth 2.0 par code avec PKCE | 38 dans 9 services, dont `user_whoami` écrit à la main (`GET /v1/me`) ; 22 exclues | 31 lectures, 7 écritures ; 12 listes ; déclencheur `events` |
| `grist` | OpenAPI de la documentation, licence CC BY-SA 4.0 : non recopiée, empreinte notée | Clé d'API en `Bearer`, ou OAuth 2.0 par code avec PKCE ; étiquette d'adresse `team` | 50 dans 7 services, dont `user_whoami` écrit à la main (`GET /profile/user`) ; 84 exclues | 25 lectures, 25 écritures ; aucune liste paginée chez Grist ; requête SQL en lecture ; aucun déclencheur |
| `posthog` | OpenAPI servie par PostHog, **sans licence déclarée** : non recopiée, empreinte notée | Clé d'API personnelle en `Bearer` ; région `us` ou `eu` choisie par connexion | 144 dans 16 services, dont `user_whoami` écrit à la main (`GET /api/users/@me/`) ; 2 946 exclues | 73 lectures, 71 écritures ; 27 listes ; barre oblique finale des chemins ; aucun déclencheur |

**Périmètre.** Pipedrive : affaires, pistes, personnes, organisations, produits, activités, projets,
notes, fichiers en lecture, courriels en lecture, objectifs, filtres, recherche ; hors du lot : opérations
dépréciées de la v1, administration, rôles, canaux de messagerie, envois de fichiers. Klaviyo : profils,
listes, segments, événements, campagnes, modèles, flux, catalogue, coupons, avis, formulaires, mesures ;
hors du lot : API publique des sites (clé de site), objets propres, marques, facturation, travaux groupés,
création d'un flux. Figma : fichiers, commentaires, versions, projets, bibliothèques,
variables, ressources de développement ; hors du lot : rendus d'images, journaux et administration de
l'entreprise. Grist : espaces, documents, tables, colonnes, lignes, pièces jointes en lecture ; hors du lot :
écriture des droits d'accès, SCIM, administration, assistants. PostHog : analyses, tableaux de bord, drapeaux,
expériences, cohortes, personnes, sondages, enregistrements, erreurs, annotations ; hors du lot : le reste
de sa description (plus de 3 000 routes, dont beaucoup internes à son interface). Raison de chaque exclusion dans
`coverage.md`.

**Refus rendus dans un `2xx`.** Pipedrive rend `success: false` : toutes ses opérations le lisent
(`success_code`), un refus donne `CONNECT_REMOTE_REJECTED`. PostHog fait de même pour rattacher,
réunir et scinder des erreurs : ces trois opérations le lisent. Les opérations à résultat par élément
(travaux groupés de Klaviyo, produits d'une affaire en lot chez Pipedrive, actions `bulk_*` de PostHog,
archivage de réponses d'un sondage) sont exclues. Klaviyo n'abonne, ne désabonne, n'interdit et ne rétablit
un profil que par un travail qui prend une liste et ne rend aucun résultat par profil : ces quatre
opérations ne prennent qu'**un profil** ; leur réussite veut dire que le travail est accepté, pas fini.
Les options d'un champ de Pipedrive se modifient par lot : sa documentation dit l'opération atomique.

**Requêtes libres.** Grist : `sql_query` et l'adresse `GET …/sql` n'admettent qu'une instruction `SELECT`
d'après sa documentation ; seule la première est offerte, en lecture. Une telle requête peut nommer les
tables internes du document (`_grist_…` : structure, règles d'accès, déclencheurs) : elle porte donc les
droits de lecture de la clé, sans plus. D'après le code public de Grist (`grist-core`),
l'adresse et la clé d'un webhook et la clé d'un partage n'y sont pas : elles sont rangées dans la base du
service. Les réglages d'une synchronisation (`_grist_Syncs`) y sont ; leur contenu n'a pas été vérifié. Les autres opérations refusent une table dont le nom commence par
`_`. PostHog : aucune garantie de lecture seule trouvée dans sa documentation pour HogQL ; `query` et les
routes qui l'exécutent sont exclues. Une analyse ou une cohorte se définit pourtant par une requête, qui
peut contenir du HogQL : leur création et leur modification sont en écriture, signalées sensibles. Les
filtres `properties` et `having_predicates` de quelques listes admettent aussi une expression.

**Portées OAuth.** Klaviyo, Figma : chaque opération exige la portée que sa description nomme ; chez Figma, `files:read`, large et
dépréciée, n'est pas proposée. Grist :
portées de la documentation ; `user.profile:read` par défaut. Pipedrive : les portées se choisissent dans
l'application chez Pipedrive ; la description donne des **alternatives** (`deals:read` ou `deals:full`), que
notre contrôle ne sait pas exprimer : seules les portées communes à toutes les alternatives sont exigées,
les autres refus viennent de Pipedrive. PostHog n'a pas d'OAuth ici (ci-dessous) ; la clé personnelle doit
porter `user:read` pour l'essai.

**Secrets.** Retirés des réponses, jamais saisis, ou opérations exclues :

* Pipedrive : adresses de copie cachée (`cc_email`, `smart_bcc_email`, `deal_dropbox_bcc`,
  `person_dropbox_bcc` : qui les connaît écrit dans la fiche), lien d'une réunion
  (`conference_meeting_url`), adresses du stockage (`body_url`, `s3_bucket_path`), adresse et identifiants
  d'un webhook (`subscription_url`, `http_auth_user`, `http_auth_password`) retirés ; création d'un
  webhook et liste des connexions exclues ; `user_whoami` ne rend que les identifiants et le nom ;
* Klaviyo : jeton push, adresse et en-têtes d'un webhook ou d'une action de flux (`endpoint_url`,
  `headers`, `/**/message/url`, `/**/definition/url`), `screenshot_url` retirés ; création et modification
  d'un webhook (`secret_key`) exclues ;
* Figma : `passcode` et `endpoint` d'un webhook, vignettes et images à adresse signée (`thumbnailUrl`,
  `thumbnail_url`, `img_url`) retirés ; rendus d'images et création ou modification d'un webhook exclus ;
* Grist : `unsubscribeKey`, `url` et `authorization` d'un webhook retirés ; jeton d'accès aux pièces
  jointes, création et modification d'un webhook, partages et clés exclus ;
* PostHog : `media_preview_urls` (adresses signées) retiré ; clés de projet et personnelles, partages,
  intégrations, destinations, comptes, projets et configuration distante déchiffrée exclus ; `user_whoami`
  ne rend que l'identifiant et le nom ; les jetons de projet que la réponse porte (`api_token`,
  `secret_api_token`, `live_events_token`) sont retirés avant toute lecture.

Laissés, avec leur raison : Pipedrive, `field_key`, `field_code`, `key`, `key_string`, `icon_key`,
`filter_code` (noms de champs et d'icônes), `pic_hash`, `icon_url` et photos de profil (images),
`url` d'un fichier (route de l'API, qui demande le jeton) ; Klaviyo, `public_api_key` (clé publique,
écrite dans les pages des sites), `pin_color`, `unique_code` d'un coupon (la donnée demandée) et empreintes
de l'adresse d'un profil ; Figma, `file_key` et les clés de composants (identifiants, sans droit
d'accès) ; PostHog, `colorToken`, `cache_key`, `feature_flag_key`, `productKey` (noms) et
`has_encrypted_payloads` (indicateur). Le contenu d'une fiche, d'un tableau ou d'un événement est rendu tel
qu'une personne l'a écrit.

**Effets réels.** Signalés sensibles dans `coverage.md` : suppressions, fusions, conversions et
modifications de champs, d'entonnoirs et d'étapes (Pipedrive) ; envoi d'une campagne, effacement d'un
profil, consentements (Klaviyo) ; mise à la corbeille, suppressions et file des webhooks (Grist) ;
drapeaux, expériences, analyses et cohortes (PostHog).

**Déclencheurs.** `pipedrive` → `events` et `figma` → `events` : webhooks saisis chez le fournisseur.
Pipedrive ne signe pas : il envoie les identifiants `Basic` donnés à la création ; l'en-tête
`Authorization` entier est comparé (`shared_token`), le **secret saisi** est donc `Basic ` suivi du Base64
de `nom:mot de passe`. Figma recopie son `passcode` dans le corps (`shared_token` sur `/passcode`). Aucun
pour Klaviyo (HMAC sur le corps et un horodatage en date HTTP), Grist (corps en tableau, sans signature)
et PostHog (webhook d'une destination, dont la configuration est exclue).

**Reportés.** Pipedrive : champs personnalisés des pistes (clés propres à chaque entreprise), envoi de
fichiers. Klaviyo : envoi d'image, objets propres. Figma : jeton d'organisation, rendus d'images. Grist :
**instance hébergée par le client** (adresse libre), envoi de pièces jointes. PostHog : **instance
hébergée par le client** ; OAuth 2.0 (client public désigné par l'adresse d'un document, sans secret) ;
requêtes HogQL.

Points **à confirmer aux essais réels** : Pipedrive — nom du webhook dans `/meta/entity` ; Figma — renouvellement au point de jeton, comme
ses métadonnées publiques, alors que sa page de référence nomme encore `/v1/oauth/refresh` ; suite des
listes de webhooks et de réactions ; `403` rendu au lieu de `401` pour un jeton refusé
(`CONNECT_REMOTE_REJECTED`) ; Grist — `403` des opérations qu'un jeton OAuth ne peut pas appeler, tables
internes lisibles par `sql_query` ; PostHog — listes de personnes et de groupes, portées de la clé.

## Décisions prises au lot C11 a, absentes du plan (validées par le CTO le 2026-12-25 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Pipedrive, Klaviyo, Figma, Grist et PostHog ; Hunter reste au lot C11 |
| Pipedrive, portées | Seules les portées communes aux alternatives sont exigées ; les autres refus viennent de Pipedrive |
| Pipedrive, webhook | Identifiants `Basic` comparés en entier par `shared_token`, le secret saisi étant l'en-tête complet |
| Klaviyo, flux | Lecture, changement d'état et suppression ; aucune création d'un flux ni modification de ses actions, qui peuvent porter une adresse et des en-têtes |
| Klaviyo, consentements | Abonnement, désabonnement, interdiction et rétablissement d'un seul profil par appel |
| Grist, SQL | `sql_query` offerte en lecture, sur la foi de la documentation (`SELECT` seul) |
| Grist, moyens | Clé d'API et OAuth offerts pour toutes les opérations ; celles qu'OAuth ne permet pas sont refusées par Grist |
| PostHog, périmètre | 144 opérations sur plus de 3 000 ; aucune requête libre ; clé personnelle seule |
| PostHog, analyses et cohortes | Création et modification offertes, signalées sensibles, leur définition pouvant contenir du HogQL |
| Instances hébergées | Non offertes (Grist, PostHog) : aucun hôte libre |
| Générateur | `[inputs.list_lengths]` : nombre d'éléments admis d'une liste d'un corps ; `[paths] skip_external` : chemins décrits dans un autre fichier, absents de la description, exclus avec leur raison |
| Catégorie | `analytics` ajoutée au catalogue |

## Connecteurs du lot C10 b : relation client, courriel et abonnements

Suite des lots C9 et C10 de l'inventaire. Trois connecteurs **générés** puis relus, en version `0.1.0`.
Aucun compte créé, aucune API appelée avec une clé : essais réels à l'étape finale. Un cas enregistré
par opération, rejoué par `tests/it/execute.rs` (`recorded_cases_lot_c10_b`) ; données et opérations
jouées par `tests/connectors/<id>.test.surql`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `zoho_crm` | 55 des 121 descriptions OpenAPI 3.1 du dépôt `zoho/crm-oas` (API v8), **sans licence** : non recopiées, empreinte notée | OAuth 2.0 par code, sans PKCE ; jeton posé en `Zoho-oauthtoken {jeton}` ; centre de données `us`, `eu`, `in`, `au` ou `cn` choisi par connexion | 82 dans 7 services, dont `organization_whoami` écrit à la main (`GET /org`) ; 181 exclues | 55 lectures, 27 écritures ; 15 listes ; un seul élément par écriture, son code lu ; aucun déclencheur |
| `mailgun` | OpenAPI 3.1 de la documentation, **sans licence** : non recopiée, empreinte notée | Clé d'API en `Basic` (nom `api`) ; région `us` ou `eu` choisie par connexion | 118 dans 9 services ; 149 exclues | 44 lectures, 74 écritures ; 13 listes, arrêtées à la page vide ; essai `domain_list` ; aucun déclencheur |
| `chargebee` | OpenAPI 3.1 de `chargebee/openapi`, licence MIT recopiée avec elle (`specs/chargebee/`) | Clé d'API en `Basic`, mot de passe vide ; étiquette d'adresse `site` | 377 dans 16 services ; 143 exclues | 148 lectures, 229 écritures ; 77 listes par curseur ; clé d'idempotence sur les écritures ; essai `configuration_list` ; aucun déclencheur |

**Périmètre.** Zoho CRM : fiches de tout module (prospects, contacts, comptes, affaires, modules
propres), notes, fiches liées, conversion, étiquettes, envoi d'un courriel, et lecture des utilisateurs
et de la description des modules ; hors du lot : administration, automatisations, portails clients,
variables de l'organisation, traitements de masse, partage de fiches, fichiers, notifications. Mailgun :
envoi, domaines et DKIM, événements, listes de suppression, listes de diffusion, modèles, mesures et
seuils ; hors du lot : adresses IP dédiées, comptes et sous-comptes, réacheminements. Chargebee : clients,
abonnements, factures, avoirs, devis, commandes, transactions, catalogue, coupons, crédits, usages ; hors
du lot : tout ce qui saisit ou rend un moyen de paiement. Raison de chaque exclusion dans `coverage.md`.

**Résultat par élément dans un `2xx` (Zoho CRM).** Une écriture de Zoho prend une liste et rend un
statut par élément dans un `201`, un `202` ou un `207`. Chaque écriture ne prend ici qu'**un élément** ;
son code (`/data/0/code`…) est lu : tout autre code que celui du succès donne
`CONNECT_REMOTE_REJECTED`, jamais une réussite. Les opérations sur plusieurs éléments sont exclues.

**Centre de données (Zoho CRM).** L'API, le point de jeton et la révocation sont ceux du centre choisi.
La page d'autorisation est `accounts.zoho.com` pour `us`, `eu`, `in` et `au`, `accounts.zoho.com.cn`
pour `cn`, comme la documentation le demande. Le client OAuth de Zoho doit être ouvert aux centres
voulus ; Zoho peut lui donner un **secret différent par centre** : il faut alors une application de
Lyxal par centre. Une personne dont le compte est dans un autre centre que celui choisi est refusée au
point de jeton, son code n'est jamais envoyé ailleurs.

**Portées OAuth (Zoho CRM).** `ZohoCRM.org.READ` par défaut (pour « qui suis-je ») ; chaque opération
exige la sienne. Une opération sur les fiches vaut pour tout module : elle exige la portée générale
`ZohoCRM.modules.READ`, `CREATE`, `UPDATE` ou `DELETE`, et non la portée d'un seul module
(`ZohoCRM.modules.leads.READ`), que notre contrôle ne sait pas déduire. Poser ou retirer des étiquettes
exige `ZohoCRM.modules.ALL` d'après la description.

**Secrets.** Retirés des réponses, jamais saisis, ou opérations exclues :

* Zoho CRM : portails clients, variables de l'organisation (on y range des clés), webhooks,
  abonnements à jeton, fichiers et adresses de téléchargement (`$download_url`) exclus ;
  « qui suis-je » ne rend que l'identifiant et le nom de l'organisation ;
* Mailgun : `smtp_password` d'un domaine, `archive_to` (adresse d'archivage), adresses des messages
  conservés dans les événements et les journaux (`url`) retirés ; identifiants SMTP, clés d'API, clé de
  signature des webhooks, webhooks, réacheminements, réglage des alertes et messages conservés exclus ;
  les opérations DKIM ne reçoivent ni ne rendent de clé privée ;
* Chargebee : carte, compte bancaire, moyen de paiement, jeton du moyen de paiement
  (`payment_method.reference_id`), numéro masqué, `iin`, `last4`, données de la passerelle et de 3-D
  Secure, liens de parrainage, `destination_url`, contenu des événements retirés ; moyens et intentions
  de paiement, pages hébergées, accès au portail, adresses de téléchargement signées, journal de la
  passerelle, reçus d'achat d'une boutique d'applications et webhooks exclus.

Laissés, avec leur raison : Mailgun, `smtp_login` (nom, sans le mot de passe), `storage.key`
(identifiant d'un message, inutile sans la clé d'API), `webhooks_redact_pii` (réglage),
`signing_domain` (nom public) et l'identifiant d'une clé d'API ; Zoho CRM, `_pin_order` (rang d'une vue).
Une fiche de Zoho porte les champs de l'organisation : ce qu'une personne y écrit est rendu tel quel.

**Effets réels.** Signalés sensibles dans `coverage.md` : suppressions et effacements entiers d'une
liste, clés DKIM, plafond mensuel et envoi d'un message (Mailgun) ; encaissements, remboursements,
annulations, résiliations et transferts (Chargebee) ; conversion d'un prospect, changement de
propriétaire et envoi d'un courriel (Zoho CRM). Un encaissement de Chargebee se fait sur un moyen de
paiement **déjà enregistré** chez Chargebee : l'appelant peut le désigner par l'identifiant interne
`payment_source_id`, qui n'est ni une carte, ni un compte, ni un jeton de passerelle. Seul `chargebee`
déclare une clé d'idempotence.

**Déclencheurs.** Aucun : Mailgun écrit sa signature **dans le corps** (`signature.timestamp`, `token`,
`signature`), que la vérification `hmac`, qui lit un en-tête, ne sait pas prendre ; Chargebee ne signe
pas ses webhooks ; les notifications de Zoho expirent et n'ont qu'un jeton recopié dans le corps.

**Reportés.** Zoho CRM : centres du Japon, du Canada et d'Arabie saoudite (adresse d'autorisation non
documentée pour eux), bacs à sable, pièces jointes, traitements de masse, filtres en JSON des listes
liées. Mailgun : région `au` (réservée à certains contrats), pièces jointes et message MIME tout fait,
liste d'adresses toujours admises pour un domaine entier. Chargebee : relevés de mesure et offres,
servis par d'autres hôtes que celui du site.

Points **à confirmer aux essais réels** : Mailgun — formulaire simple au lieu de `multipart` (ses
bibliothèques l'emploient) ; Chargebee — écriture de `group_by`, répété comme la description le dit ;
Zoho CRM — révocation en formulaire, comme sa bibliothèque officielle, `prompt=consent` à chaque
autorisation, portée des étiquettes.

## Décisions prises au lot C10 b, absentes du plan (validées par le CTO le 2026-12-25, délégation)

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Zoho CRM, Mailgun et Chargebee ; un connecteur par service de Zoho, à commencer par le CRM |
| Zoho CRM, écritures | Un seul élément par appel, son code lu ; aucun appel sur plusieurs éléments |
| Zoho CRM, portées | Portées générales des modules, pas celles d'un seul module |
| Zoho CRM, centres | `us`, `eu`, `in`, `au`, `cn`, sans valeur par défaut |
| Mailgun, corps | Formulaire simple, sans fichier ; région sans valeur par défaut |
| Chargebee, paiement | Aucune donnée de carte, de compte ou de passerelle saisie ni rendue ; encaissement et remboursement offerts, marqués sensibles, sur un moyen de paiement déjà enregistré (`payment_source_id`, identifiant interne) |
| Chargebee, filtres | Opérateurs en double (`not_in`, `is_not`, `on`…) retirés de cinq listes, une requête portant 64 paramètres au plus |
| Format | `stop_on_empty` accepté pour `next_url`, contrôlé par `ConnectorPackage`, lu par les fonctions de réponse déclarée |
| Générateur | `[body] multipart_as_form` ; `[inputs] form_texts`, `single_items`, `query_omitted` par opération ; `example: null` d'un champ non nul ignoré ; formulaire décrit sans champ : aucun corps |

## Connecteurs du lot C10 a : rendez-vous, projets, support client, courriel et fichiers

Reste du lot C9 (Acuity Scheduling) et début du lot C10 de l'inventaire. Cinq connecteurs **générés**
puis relus, en version `0.1.0`. Aucun compte créé, aucune API appelée avec une clé : essais réels à
l'étape finale. Un cas enregistré par opération au moins, rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c10_a`) ; données et opérations jouées par `tests/connectors/<id>.test.surql`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `acuity` | OpenAPI par page de la référence, sans licence : **réécrite par Lyxal** d'après elle (`specs/acuity/`) | Identifiant et clé d'API en `Basic`, ou OAuth 2.0 par code (portée unique `api-v1`) | 30 dans 5 services, dont `user_whoami` écrit à la main (`GET /me`) ; 7 exclues | 20 lectures, 10 écritures ; aucune liste paginée chez Acuity ; erreurs sur `/error` ; déclencheur `events` |
| `linear` | Schéma GraphQL public du dépôt `linear/linear`, licence MIT recopiée | Clé d'API posée telle quelle dans `Authorization`, ou OAuth 2.0 par code avec PKCE (`read`, `write`) | 199 dans 7 services, dont `user_whoami` écrit à la main ; 395 champs racines exclus | 69 lectures, 130 écritures ; 33 listes par curseur ; `success: false` lu comme un refus ; déclencheur `events` |
| `intercom` | OpenAPI 2.19 de `intercom/Intercom-OpenAPI`, licence MIT recopiée | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code (droits choisis dans l'application chez Intercom, aucune portée demandée) | 213 dans 7 services, dont `user_whoami` écrit à la main (`GET /me`) ; 79 exclues | 104 lectures, 109 écritures ; 30 listes ; en-tête `Intercom-Version` fixé ; région `us`, `eu` ou `au` choisie par connexion ; déclencheur `events` (lot F5) |
| `sendgrid` | 27 descriptions de `twilio/sendgrid-oai`, licence MIT recopiée | Clé d'API en `Bearer` | 187 dans 11 services ; 26 exclues, et les fichiers non repris nommés ci-dessous | 100 lectures, 87 écritures ; 21 listes ; essai `scope_list` (droits de la clé) ; région `global` ou `eu` choisie par connexion ; aucun déclencheur |
| `box` | Trois descriptions de `box/box-openapi` (versions 2.0, 2025.0, 2026.0), licence Apache 2.0 recopiée | OAuth 2.0 par code | 198 dans 11 services, dont `user_whoami` et trois modifications en JSON Patch écrites à la main ; 189 exclues | 89 lectures, 109 écritures ; 38 listes (curseur, rang, corps) ; déclencheur `events` (lot F5) |

**Périmètre.** Acuity : tout sauf les webhooks, la création et le contrôle d'un code de forfait et le
lien de visioconférence. Linear : tickets, projets, cycles, initiatives, documents, équipes, demandes
de clients, vues, modèles ; hors du lot : administration de l'espace, intégrations, notifications,
agents, abonnements en direct. Intercom : conversations, tickets, contacts, entreprises, centre
d'aide, données ; hors du lot : agent automatique (Fin), exports, journaux d'administration, listes
blanches, appels groupés. SendGrid : fichiers entiers non repris, car ils servent des secrets ou des
comptes (`api_keys`, `subusers`, `teammates`, `sso`, `partner`, `account_provisioning`, accès par
adresse IP, `enforced_tls`, adresses IP, `reverse_dns`, webhooks, intégrations) ou sont l'ancienne
API marketing. Box : ce qui s'exprime en JSON ; **le contenu des fichiers n'est ni envoyé ni
téléchargé** (l'envoi passe par un autre hôte en `multipart`, le téléchargement par une redirection
vers une adresse signée) ; hors du lot aussi : conservation légale, barrières d'information,
stockage, Doc Gen (nom de la portée OAuth non documenté). Raison de chaque exclusion dans
`coverage.md`.

**Refus rendus dans une réponse `200`.** Chaque écriture de Linear rend `success` : une valeur autre
que `true` donne `CONNECT_REMOTE_REJECTED`, jamais un succès ; une réponse à `errors` n'en est pas un
non plus. Les opérations groupées à résultat par élément sont exclues (éléments d'un hub de Box, qui
répond en `207` ; actions groupées d'Intercom et de Linear).

**Portées OAuth.** Une opération à portée fine demande **sa** portée, même
quand la connexion a la portée large qui la couvre chez le fournisseur : notre contrôle compare
des noms, il ne connaît pas les équivalences. Une portée large qu'aucune opération n'exige n'est
jamais offerte.

* `linear` : `read` par défaut, `write` pour les écritures ; les portées partielles
  (`issues:create`, `comments:create`) et `admin` ne sont pas offertes. Une connexion qui lit et
  écrit demande les deux.
* `box` : la description ne déclare aucune portée ; celles des opérations viennent de la page
  publique « Box API scopes » : `root_readonly` (par défaut) pour lire, `root_readwrite` pour écrire,
  puis `manage_managed_users`, `manage_groups`, `manage_enterprise_properties`,
  `sign_requests.readwrite`, `ai.readwrite` et `manage_triggers`. `root_readwrite` couvre la lecture
  chez Box : une connexion qui lit et écrit demande pourtant les deux.
* `intercom` : aucune portée dans la demande ; un droit absent de l'application est refusé par
  Intercom à l'appel.

**Secrets.** Retirés des réponses, jamais saisis, ou opérations exclues :

* Acuity : page de confirmation personnelle d'un rendez-vous (`confirmationPage`), code d'un forfait
  (`certificate`), lieu (`location`, qui porte le lien d'une visioconférence), code d'intégration du
  compte ;
* Linear : lien d'invitation d'une équipe (`inviteHash`), calendriers à jeton (`calendarHash`,
  `cycleCalenderUrl`), réglages de sécurité et d'intégrations de l'espace, partages, jamais demandés ;
  clés d'API, webhooks, invitations, adresses de téléversement et sessions exclus ;
* Intercom : enregistrements et transcriptions d'appel, adresses signées des pièces jointes et des
  fichiers d'un ticket, image signée d'une actualité ; jetons d'identité et jeton d'accès au flux
  d'une conversation exclus ;
* SendGrid : adresse signée du fichier d'erreurs d'un import (`errors_url`) ; clés d'API,
  sous-utilisateurs, coéquipiers, certificats et clés de webhook exclus ; action au nom d'un
  sous-utilisateur (`on-behalf-of`) jamais offerte ;
* Box : lien partagé et ses dérivés (`shared_link`, `download_url`, `vanity_url`…), adresses
  d'aperçu et de signature, représentations, jetons, codes à usage unique, mot de passe d'un
  signataire, adresse de dépôt par courriel d'un dossier : ni rendus ni saisis ; échange de jetons,
  liens partagés, archives ZIP et webhooks exclus.

Laissés, avec leur raison : Intercom, `url` d'un article ou d'une page de départ, avatars et adresse
d'une visite guidée (publics) ; Linear, `url` d'un ticket ou d'un document (page ouverte après
connexion) ; SendGrid, `api_key_id` (identifiant, pas la clé) et données DNS de DKIM (publiques) ;
Box, `url` d'un signet (donnée saisie par une personne) et `avatar_url` (page qui demande un jeton).
Le texte d'un message est rendu tel quel : le HTML d'une conversation Intercom peut porter l'adresse
signée d'une image insérée, qu'un retrait par nom ne voit pas.

**Effets réels.** Signalés sensibles dans `coverage.md` : suppressions, fusion de clients de Linear,
programmation d'une campagne SendGrid, effacement d'un destinataire, transfert des fichiers d'une
personne chez Box, annulation d'un rendez-vous Acuity. `email_send` (SendGrid) et `message_create`
(Intercom) envoient aussitôt. Aucune clé d'idempotence n'est déclarée pour les écritures reprises :
une écriture d'issue inconnue n'est jamais rejouée.

**Déclencheurs.** `acuity` → `events` (`X-Acuity-Signature`, HMAC-SHA256 du corps en Base64, clé :
clé d'API, corps de formulaire) ; `linear` → `events` (`Linear-Signature`, HMAC-SHA256 du corps en
hexadécimal, identifiant `Linear-Delivery`) ; `intercom` et `box` → `events` (lot F5, « Corrections du
lot F5 »). Webhooks créés chez le fournisseur, secret saisi. `sendgrid` n'en a **aucun** : signature
ECDSA P-256, que `lyxal_crypto` ne vérifie pas.

**Évalués, non écrits** (documentation publique seulement) :

* **Mailgun** et **Chargebee** : écrits au lot C10 b (ci-dessous).
* **BambooHR** : OpenAPI 3.1 publiée par l'éditeur, sans licence (396 opérations) ; OAuth 2.0 par
  code au point de jeton du sous-domaine de l'entreprise (étiquette d'adresse). Données très
  personnelles (salaires, numéros d'identité, comptes bancaires) : relecture longue. Webhooks signés
  en HMAC-SHA256 du corps et d'un horodatage d'en-tête (forme de l'horodatage à vérifier).
* **SurveyMonkey** : écrit au lot C12 a (ci-dessus).
* **Harvest** : documentation HTML précise, aucune description lisible par machine ; jeton en
  `Bearer` ou OAuth 2.0, avec l'en-tête `Harvest-Account-Id` obligatoire (compte à choisir par
  connexion : la configuration doit pouvoir remplir un en-tête) ; aucun webhook documenté.

Points **à confirmer aux essais réels** : Acuity — corps des réponses (la référence en montre des
exemples, pas toujours le schéma) ; Linear — complexité des documents, débit ; Intercom — `[]` des
listes à virgules, reprise d'une recherche (`pagination.starting_after` écrit par l'appelant) ;
SendGrid — `category_stat_list` ne prend qu'une catégorie, `GET /v3/scopes` avec une clé
restreinte ; Box — portées des hubs et des modèles de métadonnées, listes répétées (`level`,
`parent`, `ancestor`, `senders`), rang au plus 9 999 des listes par décalage.

## Portées OAuth de Zendesk (correction du lot C10 a)

La portée `write` était offerte sans qu'aucune opération l'exige : une connexion ouverte avec elle
était refusée par notre contrôle à chaque écriture. Elle n'est plus offerte ; demandée, l'ouverture
du parcours est refusée (`CONNECT_SCOPE_UNKNOWN`). Les portées fines restent exigées telles quelles
(`tickets:write`, `users:read`…) : une opération à portée fine demande sa portée **même si `read`
est accordée**. `read` ne reste que pour cinq opérations auxquelles Zendesk ne donne aucune portée
fine. Essais : `tests/portees.test.surql`.

## Choix de formes lus en entier (correction du générateur, lot C10 a)

`merge_alternatives` réunit les formes au choix d'un corps, mais ne gardait d'une propriété commune
que la description de la première : une valeur admise par une autre forme était refusée. Les valeurs
admises et les bornes sont maintenant réunies. Un connecteur livré était touché : `zendesk`, où
`separation.scope` d'une personne ne prenait qu'une valeur sur deux (`account`, `brand`) dans cinq
écritures ; version gardée en `0.1.0`.

## Décisions prises au lot C10 a, absentes du plan (validées par le CTO le 2026-12-25 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Acuity Scheduling, Linear, Intercom, SendGrid et Box ; Mailgun, Chargebee, BambooHR, SurveyMonkey et Harvest évalués seulement |
| Description d'Acuity | Réécrite par Lyxal d'après la référence publique : faits seulement, valeurs fictives |
| Portées de Zendesk | `write` retirée des portées offertes ; portées fines exigées même avec `read` |
| Portées de Box | Tirées de la page publique « Box API scopes », la description n'en déclarant aucune |
| Contenu des fichiers de Box | Ni envoyé ni téléchargé ; liens partagés ni rendus ni posés |
| Linear, champs retirés | Liens d'invitation, calendriers à jeton, réglages de sécurité et partages jamais demandés |
| Générateur | `[graphql] success_field` ; `merge_alternatives` réunit les valeurs admises de toutes les formes et lit celles sans type ; sigle au pluriel (`addonIDs`) en un seul segment |

## Corrections du lot C8 c aux connecteurs livrés

Versions gardées (jamais livrées), aucun code d'erreur ni règle du Core ajouté.

* **Listes de valeurs à texte vide.** La règle `enum` du Core refuse une liste qui contient `""` :
  l'appel échouait (`CORE_INVALID_ARGUMENT`) dès que le champ était rempli. Le générateur déclare
  `enum_any` pour ces listes ; la valeur est toujours contrôlée et le texte vide admis (chez Stripe,
  il efface un réglage). Corrigés : `stripe` (47 champs), `sellsy` (8, séparateur fait d'une
  espace), `axonaut` (2), `lemlist` (1) et les trois champs d'inscription de `zoom`, dont la liste
  de valeurs est de nouveau contrôlée.
* **Corps de message tronqués à 4 096 caractères.** `[inputs.text_lengths]` : 1 000 000 de
  caractères pour un corps HTML (4 octets par caractère au plus : sous le corps de requête de 4 Mio
  du transport), 200 000 pour un texte brut ; le service applique sa propre limite. Corrigés :
  `brevo`, `mailjet`, `front`, `lemlist`, `sellsy`, `evoliz`, `infomaniak`, `microsoft` (corps
  d'un message, d'un commentaire, page OneNote) et `scaleway`.
* **Curseur de page et filtre contraire offerts ensemble.** Le curseur de la page suivante
  s'ajoutait au filtre de l'appelant.
  * `discord` : `channel_message_list`, `guild_ban_list` et `my_guild_list` ne sont plus paginées
    et gardent tous leurs filtres. `after` (lire les nouveautés) et `around` (l'entourage d'un
    message) sont les usages courants d'un robot, et une suite automatique vers le passé n'en sert
    aucun : l'appelant demande la page suivante avec le filtre de son choix.
  * `github` : alertes de code et de secrets d'un dépôt suivies par l'en-tête `Link`.
  * `whatsapp` : `before` retiré de dix listes suivies par `after` ; `zoom` : `page_number` retiré
    de neuf listes suivies par jeton.
  * `lemlist` : `campaign_list` et `schedule_list` ne sont plus paginées (le décalage est ignoré
    quand un numéro de page est donné).
  * `trello` : `member_notification_list` n'a pas le défaut (pages par numéro, `before` est un
    simple filtre) ; inchangée.
* **`scaleway`** : la description a changé de route (`…/move-regional-ipam-ip`) ; l'opération
  `lb_ipam_ip_move` la suit.

## Connecteurs du lot C8 c : formulaires, bases, marketing et comptabilité

Fin du lot C8 de l'inventaire, sauf Telegram (reporté, ci-dessous). Quatre connecteurs **générés**
depuis la description publiée par le fournisseur puis relus, un **écrit à la main**
(`quickbooks`), en version `0.1.0`. Aucun compte créé, aucune API appelée avec une clé : essais
réels à l'étape finale. Un cas enregistré par opération au moins, rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c8_c`) ; données et opérations jouées par `tests/connectors/<id>.test.surql`.
Aucune des quatre descriptions n'a de licence : **non recopiées**, adresse et empreinte notées dans
`coverage.md`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `typeform` | OpenAPI 3.0 de la référence | Jeton d'accès personnel en `Bearer`, ou OAuth 2.0 par code sans PKCE (`accounts:read offline`) | 38 dans 8 services, dont `account_whoami` écrit à la main (`GET /me`) ; 12 exclues | 18 lectures, 20 écritures ; 4 listes par numéro de page, réponses par `before` ; portées par opération ; région `us` ou `eu` choisie par connexion ; 2 appels par seconde (limite documentée) ; déclencheur `events` |
| `airtable` | OpenAPI 3.1 embarquée dans la page de référence | Jeton personnel en `Bearer`, ou OAuth 2.0 par code avec PKCE (`schema.bases:read`) | 56 dans 7 services, dont `user_whoami` et `record_list` écrits à la main ; 55 exclues | 15 lectures, 41 écritures ; enregistrements par curseur dans le corps ; 5 appels par seconde (limite documentée) ; aucun déclencheur |
| `jotform` | OpenAPI 3.0 de la référence (exemples sans schémas de réponse) | Clé d'API dans l'en-tête `APIKEY` ; étiquette d'adresse `region` (`api`, `eu-api`, `hipaa-api`) | 38 dans 6 services, dont 6 écrites à la main (`user_whoami`, réponses, modification d'une question) ; 22 exclues | 21 lectures, 17 écritures ; listes par décalage ; 5 appels par seconde (choix prudent, aucune limite publiée) ; aucun déclencheur |
| `activecampaign` | Blocs OpenAPI des pages de la référence API v3, réunis | Clé d'API dans l'en-tête `Api-Token` ; étiquette d'adresse `account` (`https://{account}.api-us1.com/api/3`) | 197 dans 11 services, dont `user_whoami` écrit à la main (`GET /users/me`) ; 377 exclues | 97 lectures, 100 écritures ; 43 listes par décalage ; réponses entières (objets liés gardés) ; 5 appels par seconde (limite documentée) ; aucun déclencheur |
| `quickbooks` | Aucune description publique : schémas XSD du SDK Java et ligne de commande officielle d'Intuit (Apache 2.0) | OAuth 2.0 par code sans PKCE (client en `Basic`), entreprise en étiquette d'adresse `realm_id` | 51 dans 8 services, dont 2 à fonctions propres (`user_whoami`, `record_list`) | 18 lectures, 33 écritures ; 8 appels par seconde (choix prudent, à confirmer) ; déclencheurs `events` et `events_legacy` (lot F5) |

**QuickBooks, étendue.** Les noms des champs viennent des schémas XSD, les adresses, les formes
d'appel, les erreurs et la signature des webhooks de la ligne de commande officielle. Clients, fournisseurs, articles,
factures, devis, paiements reçus, reçus de vente, avoirs, factures de fournisseurs, leurs
paiements, dépenses et dépôts : lecture, création, modification partielle, suppression ou annulation,
selon ce que la ligne de commande fait elle-même ; comptes et salariés en lecture ;
`record_list` lit 20 sortes de fiches par le langage de requête (condition `where` de l'appelant,
lecture seulement). `realm_id` est saisi à la création de la connexion (l'adresse de retour
d'Intuit le porte aussi, mais le parcours OAuth ne lit pas ce paramètre) ; une entreprise autre que
celle autorisée est refusée par Intuit, et l'essai (`company_info_get`) le montre. L'identité du
compte est celle de la personne Intuit (`sub`).

**Périmètre d'ActiveCampaign.** Gardés : contacts et champs, listes et étiquettes, affaires,
comptes, tâches et notes, campagnes, messages, automatisations, commerce et objets personnalisés.
Écartés : IA, SMS, WhatsApp, agendas, objectifs, segments, suivi du site, archives, réglages, marque,
fichiers et webhooks ; raison de chacune dans `coverage.md`.

**Secrets.** Retirés des réponses, ou opérations exclues :

* Typeform : adresses des fichiers, vidéos et sons envoyés par un répondant (`file_url`,
  `file_urls`, `video_url`, `audio_url`), secret et adresse de rappel d'un webhook ; opérations de
  téléchargement et de téléversement exclues ;
* Airtable : adresse signée d'une pièce jointe et de ses miniatures, à chaque place où un
  enregistrement est rendu (fiche, liste, commentaire, charge d'un webhook), photo de profil, adresse
  de rappel d'un webhook ; `cellFormat` n'est pas offert (le format texte écrirait l'adresse signée
  dans la valeur) ; création de webhook (elle seule rend le secret MAC), partages publics et
  révocation d'une clé exclus ;
* Jotform : réponse d'une question de fichier ou de signature, ou toute valeur qui porte une adresse
  de dépôt (`answer_withheld: true` à la place), adresse d'un fichier, mots de passe et clés que des
  réglages de formulaire peuvent porter ; réglages du compte (question de sécurité) et webhooks
  exclus ;
* ActiveCampaign : empreinte d'un contact (`hash`, clé de ses liens personnels), adresse de
  commande d'un acheteur (`orderUrl`), jetons Twitter d'une liste ;
* QuickBooks : lien de paiement d'une facture (`InvoiceLink`) et son code, numéros de sécurité
  sociale et identifiants fiscaux (`BusinessNumber`, `GSTIN` et `EmployerId` compris), numéros de
  compte bancaire (`BankNum` d'un compte, compte tiré d'un chèque, domiciliation), données de carte,
  adresses temporaires de fichier ; pièces jointes non reprises.

Laissés, avec leur raison : `token` d'une réponse Typeform (identifiant de la réponse, sans droit),
`_links` et adresses publiques d'un formulaire Typeform ; identifiants d'invitation d'Airtable (sans
le lien), code d'erreur d'une charge de webhook ; `URL` d'une réponse Jotform et `links`
d'ActiveCampaign (adresses d'API, inutiles sans la clé) ; adresses publiques d'un formulaire, d'un
logo ou d'un produit d'ActiveCampaign ; site web d'un client, `SyncToken` (numéro de version) et
références de paiement de QuickBooks.

**Déclencheurs.** `typeform` → `events` : webhook créé chez Typeform avec un secret choisi par la
personne, `Typeform-Signature` (`sha256=`, HMAC-SHA256 en Base64). `quickbooks` → `events` : webhook de
l'application Intuit, `intuit-signature` (HMAC-SHA256 en Base64), liste CloudEvents dont chaque
élément est rangé à part (lot F5) ; `events_legacy` lit l'ancienne forme. Les trois autres n'en ont **aucun** : le secret MAC
d'Airtable n'est rendu qu'à la création par l'API ; les webhooks de Jotform et d'ActiveCampaign ne
sont pas signés.

**Telegram reporté.** Le jeton du robot est dans le chemin de l'adresse (`/bot<jeton>/<méthode>`) :
aucun moyen d'authentification ne sait y poser un secret. Il faudrait une forme d'application de
plus (secret dans un segment du chemin, posé au dernier moment par `lyxal_outbound`), avec
l'adresse masquée dans les erreurs, les journaux, les mesures et les redirections. Le reste
convient : `X-Telegram-Bot-Api-Secret-Token` se vérifie par `shared_token`, les refus
(`ok: false`) par `success_code` ou `slack_ok`. Besoin signalé, rien d'écrit.

Points **à confirmer aux essais réels** : Typeform — comptes du second centre de données européen
(`api.typeform.eu` existe et répond au point de jeton ; non offert) ; Airtable — débit (un `429` sans
délai demande 30 s d'attente, que nos reprises n'attendent pas) et portée de `GET /v0/meta/whoami` ; Jotform — formes des réponses
(la description n'a que des exemples), débit ; ActiveCampaign — comptes sur un autre hôte que
`api-us1.com`, taille d'une page, refus rendu dans un `200` (`success: false`) ; QuickBooks — réponses
de création et de suppression, champs admis selon le pays de l'entreprise.

## Décisions prises au lot C8 c, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Cinq services du lot C8, nommés « C8 c » ; ActiveCampaign borné ci-dessus ; Telegram reporté |
| QuickBooks écrit à la main | Champs des schémas XSD et appels de la ligne de commande d'Intuit ; entrées déclarées champ par champ, lignes d'un document contrôlées en taille seulement (leur forme dépend du type de ligne) |
| QuickBooks, `realm_id` saisi | Étiquette d'adresse de configuration : le parcours OAuth ne lit pas le paramètre `realmId` de l'adresse de retour |
| QuickBooks, identifiants fiscaux et numéros de compte bancaire | Retirés partout, même masqués par Intuit ; jamais saisis. Le numéro d'un compte dans le plan comptable (`AcctNum`) est rendu |
| Identité Typeform | Adresse électronique du compte : `GET /me` ne rend aucun identifiant ; un compte qui change d'adresse demande une nouvelle connexion |
| Identité ActiveCampaign | Identifiant de la personne, unique dans son compte seulement (étiquette `account`) |
| Jotform, réponses | Fichiers et signatures retirés par une fonction propre ; un refus (`responseCode` différent de 200) est un échec |
| Airtable, enregistrements | `record_list` déclarée à la main (`POST …/listRecords`) : filtres et tris longs dans le corps |
| Données d'un webhook Typeform | Rangées telles que reçues : elles peuvent porter l'adresse d'un fichier de répondant (téléchargement soumis au jeton d'accès) ; le retrait de champs à la réception est un besoin déjà signalé |
| Discord, listes à filtres contraires | Non paginées, tous les filtres gardés (raison ci-dessus) |
| Longueurs des corps de message | 1 000 000 (HTML) et 200 000 (texte) caractères |
| Générateur | `enum_any` pour une liste à texte vide ; corps décrit sous le seul type `*/*` lu comme du JSON |
| Catégorie | `forms` ajoutée (Typeform, Jotform) |

## Connecteurs du lot C8 b : communauté, marketing, site web, réunions et tableaux

Suite du lot C8 de l'inventaire. Cinq connecteurs **générés** depuis la description publiée par le
fournisseur, puis relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte créé,
aucune API appelée avec une clé : essais réels à l'étape finale. Un cas enregistré par opération
(plus un `404` et un `429` par service), rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c8_b`) ; données et opérations jouées par `tests/connectors/<id>.test.surql`.
Les descriptions de Discord et de Webflow, sous licence MIT, sont recopiées avec le texte de la
licence (`specs/discord/`, `specs/webflow/`) ; celles de Mailchimp (licence propriétaire), de Zoom
et de monday.com (aucune licence) sont **non recopiées**, adresse et empreinte notées dans
`coverage.md`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `discord` | OpenAPI 3.1 du dépôt `discord/discord-api-spec`, MIT, recopiée | Jeton de robot (`token_template = "Bot {token}"`), ou OAuth 2.0 par code avec PKCE (portée `identify` : identité d'une personne) | 181 dans 13 services, dont le « qui suis-je » `user_whoami` écrit à la main (`GET /users/@me`) ; 70 exclues | 89 lectures, 92 écritures ; 1 liste par identifiant (`guild_member_list`, `after`), les autres demandées page par page ; 50 appels par seconde ; aucun déclencheur |
| `mailchimp` | Swagger 2.0 de la Marketing API 3.0 | Clé d'API en `Bearer`, ou OAuth 2.0 par code sans PKCE ; centre de données en étiquette d'adresse `dc` (`https://{dc}.api.mailchimp.com/3.0`) | 288 dans 10 services, dont `account_whoami` écrit à la main (`GET /3.0/`) ; 22 exclues | 144 lectures, 144 écritures ; 53 listes par décalage jusqu'au total, 3 par curseur ; contenu d'une campagne jusqu'à 1 000 000 de caractères ; 10 appels par seconde ; déclencheur `events` |
| `webflow` | OpenAPI 3.1 de la Data API v2 (dépôt `webflow/openapi-spec`), MIT, recopiée | Jeton de site en `Bearer`, ou OAuth 2.0 par code sans PKCE | 116 dans 11 services, dont `user_whoami` écrit à la main (`GET /token/authorized_by`) ; 11 exclues | 56 lectures, 60 écritures ; 20 listes par décalage jusqu'au total ; portées exigées par opération, sauf celles où la description et la documentation se contredisent ; 1 appel par seconde ; déclencheur `events` (lot F5) |
| `zoom` | 3 descriptions OpenAPI de la documentation de Zoom (réunions, utilisateurs, téléphonie) | OAuth 2.0 par code seul (client en `Basic`, sans PKCE) | 189 dans 8 services, dont `user_whoami` écrit à la main (`GET /users/me`) ; 505 exclues, dont celles hors du périmètre | 105 lectures, 84 écritures ; 43 listes par `next_page_token` ; 10 appels par seconde ; aucun déclencheur |
| `monday` | Schéma GraphQL (SDL) de l'API `2026-10`, chaîne G2 | Jeton d'API, ou OAuth 2.1 par code avec PKCE ; jeton posé tel quel dans `Authorization` pour les deux (`token_template = "{token}"`) | 93 dans 9 services, dont 4 écrites à la main (`user_whoami`, `board_item_list`, `item_search`, `item_next_page_list`) ; 246 champs racines exclus | 28 lectures, 65 écritures ; en-tête `API-Version` fixé ; éléments d'un tableau suivis par `next_items_page` ; `Idempotency-Key` sur chaque écriture ; 10 appels par seconde ; aucun déclencheur |

**Périmètre de Zoom.** Gardés : réunions, webinaires, inscrits, enregistrements, rapports,
utilisateurs, groupes, et la part courante de Zoom Phone (utilisateurs, appels, numéros, files,
messagerie vocale, SMS). Écartés : administration du compte, salles, rôles, facturation, réglages
de la téléphonie et services rares ; raison de chaque opération dans `coverage.md`.

**Périmètre de monday.com.** Espaces de travail, dossiers, tableaux, groupes, colonnes, éléments,
mises à jour, activités, documents, équipes, absences et webhooks existants. Le document généré ne
demande ni les fiches entières des personnes liées, ni les collections liées qui ont leur opération
(budget de complexité, portée `users:read`).

**Secrets.** Retirés des réponses (`output.redact`) ou jamais demandés :

* Discord : jeton et adresse d'un webhook, `session_id`, code d'invitation personnalisé d'un
  serveur, lien d'invitation du widget, adresses de rappel d'une application, adresses signées des
  pièces jointes, des images, sons et icônes des encarts, valeurs changées du journal d'audit (elles peuvent porter
  un code d'invitation) ;
* Mailchimp : identifiant des liens personnels (`unique_email_id`), partage d'un rapport
  (`share_url`, `share_password`), adresses de paiement et de commande d'un client, adresse de
  rappel d'un webhook ;
* Webflow : adresse de rappel d'un webhook, adresses de téléchargement d'une commande ;
* Zoom : liens de démarrage, d'entrée, d'inscription et de suivi, mots de passe, codes d'accès,
  clé d'animation, jeton et adresses de téléchargement ou de lecture d'un enregistrement et d'une
  transcription, texte d'audioconférence, lien personnel ;
* monday.com : `public_url` et `url_thumbnail` d'un fichier, adresse électronique d'un élément
  (qui la connaît y écrit), valeurs saisies dans une automatisation : jamais sélectionnés
  (`omit_fields`).

Aucun mot de passe, code d'accès ou clé n'est une entrée : ceux d'une réunion Zoom sont tirés par
Zoom (`default_password`).

**Exclusions.** Opérations de Discord dont le chemin porte un jeton (webhook, interaction, codes
d'invitation) ; créations de webhook ; envois multipart et téléversements à adresse signée ;
résultats rendus élément par élément ou refus rendus dans un `200` que le format ne lit pas
(publication d'articles Webflow, membres d'une équipe et `update_board` de monday.com, lots de
Mailchimp) ; opérations à jeton rendu ; opérations dépréciées ; formulaires de monday.com, désignés
par le jeton de leur lien. Raison de chacune dans `coverage.md`.

**Déclencheurs.** `mailchimp` → `events` : webhook créé chez Mailchimp et saisi,
`x-mailchimp-signature` (`t=…,v1=…` sur `timestamp.body`), corps de formulaire, type `/type`. Les
quatre autres n'en ont **aucun** : réponse exigée à Discord (`204`, ou `PONG` à un `PING`) ;
contenu `timestamp:body` de Webflow ; jeton JWT de monday.com ; événements de Zoom qui portent
liens d'entrée et mots de passe, qu'aucun retrait n'ôte avant la boîte d'arrivée. Besoins signalés.

**Générateur.** `[inputs.text_lengths]` (longueur admise d'un texte que la description ne borne
pas) et `[inputs.body_omitted]` étendu aux propriétés d'un objet (`settings/audio_conference_info`),
facultatifs : aucun autre connecteur ne change.

Points **à confirmer aux essais réels** : Discord — débit par route et délai de `retry_after` ;
Mailchimp — réponse à `GET /3.0/` (ses erreurs arrivent en `gzip` sans qu'on le demande, lues
depuis le lot F5) ; Webflow — portées des offres et des redirections ; Zoom — portées classiques et
fines ; monday.com — listes à numéro de page (demandées page par page).

## Décisions prises au lot C8 b, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Cinq services du lot C8, nommés « C8 b » ; périmètres de Zoom et de monday.com bornés ci-dessus |
| Zoom, liens d'entrée | `join_url` retiré partout, y compris à la création d'une réunion et à l'inscription : le lien porte le mot de passe ; l'invitation part de Zoom |
| Zoom, compte de service | Non offert : l'échange `account_credentials` avec `account_id` n'a pas de moyen déclaré |
| Discord, OAuth | Identité seulement (`identify`) ; les opérations d'un serveur demandent le jeton du robot |
| Webhooks | Lecture et suppression gardées ; création exclue ; déclencheur de Mailchimp seulement |
| monday.com, personnes liées | Jamais développées : identifiants et opérations propres seulement |
| monday.com, adresse d'un élément | Traitée en secret, comme celles de ClickUp et de Trello |
| Webflow, portées contradictoires | Offertes à l'autorisation, exigées par aucune opération |
| Catégories | Existantes seulement : `communication`, `telephony`, `email`, `marketing`, `ecommerce`, `productivity` |

## Connecteurs du lot C8 a : gestion du travail et prise de rendez-vous

Premiers services du lot C8 de l'inventaire. Cinq connecteurs **générés** depuis la description
publiée par le fournisseur, puis relus (points de `coverage.md` cochés), en version `0.1.0`.
Aucun compte créé, aucune API appelée avec une clé : essais réels à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c8_a`) ; données et opérations jouées par `tests/connectors/<id>.test.surql`.
La description d'Asana, sous licence Apache 2.0, est recopiée avec le texte de la licence
(`specs/asana/`) ; les quatre autres ne déclarent aucune licence : **non recopiées**, adresse et
empreinte notées dans `coverage.md`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `asana` | OpenAPI 3.0 du dépôt `Asana/openapi`, Apache 2.0, recopiée | Jeton d'accès en `Bearer`, ou OAuth 2.0 par code avec PKCE (`app.asana.com`) | 302 dans 22 services, dont le « qui suis-je » `user_whoami` écrit à la main (`GET /users/me`) ; 10 exclues | 137 lectures, 165 écritures ; corps sous `data` ; 78 listes par `offset` et `/next_page/offset` ; 2 appels par seconde (offre gratuite) ; aucune portée exigée avant l'appel (accès complet ou portées fines, qu'Asana refuse ensemble) ; déclencheur `events` |
| `clickup` | OpenAPI de l'API v2 publiée par la documentation de ClickUp | Jeton d'API personnel posé tel quel dans `Authorization` (`token_template = "{token}"`), ou OAuth 2.0 par code sans PKCE | 130 dans 17 services, dont `user_whoami` écrit à la main (`GET /v2/user`) ; 9 exclues | 50 lectures, 80 écritures ; 3 listes de tâches par numéro de page ; erreurs sur `/ECODE` ; 1 appel par seconde ; déclencheur `events` |
| `calendly` | OpenAPI de l'API v2 publiée par la documentation de Calendly | Jeton d'accès personnel en `Bearer`, ou OAuth 2.0 par code avec PKCE (`auth.calendly.com`) | 84 dans 10 services, dont `user_whoami` écrit à la main (`GET /users/me`) ; 5 exclues | 51 lectures, 33 écritures ; 29 listes par `page_token` ; une portée exigée par opération ; 1 appel par seconde ; déclencheur `events` |
| `todoist` | OpenAPI de l'API v1 unifiée publiée par la documentation de Todoist | Jeton d'API personnel en `Bearer`, ou OAuth 2.0 par code avec PKCE (portées séparées par des virgules) | 104 dans 9 services, dont `user_whoami` écrit à la main (`GET /api/v1/user`) ; 23 exclues | 49 lectures, 55 écritures ; 24 listes par `cursor` ; erreurs sur `/error_tag` ; 1 appel par seconde ; déclencheur `events` |
| `trello` | OpenAPI 3.0 de l'API REST publiée par Atlassian (`swagger.v3.json`) | Clé d'API et jeton de la personne (`composite_key`) réunis dans l'en-tête `Authorization: OAuth oauth_consumer_key="…", oauth_token="…"`, jamais dans l'adresse | 203 dans 14 services, dont `member_whoami` écrit à la main (`GET /members/me`) ; 59 exclues | 104 lectures, 99 écritures ; entrées en paramètres de requête ; listes entières ou pages demandées par l'appelant (`limit`, `before`), sauf `member_notification_list`, paginée ; 10 appels par seconde ; déclencheur `events` (lot F5) |

**Secrets.** Retirés des réponses (`output.redact`) :

* Asana : adresses signées `download_url` et `view_url` des pièces jointes ; adresse de rappel
  `target` d'un webhook ;
* ClickUp : `token` d'une vue ou d'un objet partagé, `editor_token`, adresse électronique d'une
  liste ou d'une tâche (`inbound_address` : qui la connaît y écrit), adresses des pièces jointes
  d'une tâche, secret et adresse de rappel d'un webhook ;
* Calendly : liens personnels d'annulation et de report d'un invité (`cancel_url`,
  `reschedule_url`), lien, mot de passe et données de la réunion, texte des messages envoyés,
  adresse de rappel d'un webhook. Un lien de réservation à usage unique est rendu par
  `scheduling_link_create` et `share_create`, dont il est l'objet, et retiré des lectures ;
* Todoist : code d'invitation d'un espace de travail ; jeton d'API rendu par `GET /api/v1/user` ;
  clé d'accès d'un projet partagé par lien (`public_key`), retirée des réponses et jamais une
  entrée ; adresses à usage unique du portail de facturation ;
* Trello : adresse électronique d'une carte (`email` : qui la connaît commente au nom de la
  personne), clés du calendrier et du courriel d'un tableau (`calendarKey`, `emailKey`,
  `fullEmail`), adresse de rappel d'un webhook ; jetons d'accès et données privées des Power-Ups
  ne sont ni demandés ni lus.

**Exclusions.** Créations ou modifications de webhook (elles reçoivent l'adresse de rappel, qui
porte la clé du point d'arrivée, et reçoivent ou rendent le secret) ; échanges et révocations de
jeton ; résultats rendus élément par élément dans un `200` (`POST /batch` d'Asana, `GET /batch` de
Trello, membres d'une liste de contacts de Calendly ; `/sync` de Todoist, absent de sa
description) ; exports et sauvegardes à adresse signée ; codes d'invitation dans l'adresse ; pages
de paiement et de facturation de Todoist ; adresse d'inscription qui authentifie de Trello ;
envois de fichiers multipart ; opérations dépréciées. Trello : lectures et écritures d'un seul
champ, que l'opération de l'objet couvre, et chemins mal décrits. Raison de chacune dans
`coverage.md`.

**Déclencheurs.** Webhooks créés chez le fournisseur et saisis, vérifiés par les schémas
existants : `asana` → `events` (HMAC-SHA256 du corps dans `x-hook-signature`, secret reçu par la
poignée de main `asana_hook_secret`, un élément par entrée de `/events`) ; `clickup` → `events`
(HMAC-SHA256 du corps dans `x-signature`) ; `calendly` → `events` (`calendly-webhook-signature`,
`t=…,v1=…` sur `timestamp.body`) ; `todoist` → `events` (webhook d'application,
`x-todoist-hmac-sha256` en Base64, routé par `/user_id`, identifiant `x-todoist-delivery-id`).
`trello` → `events` (lot F5) : HMAC-SHA1 du corps suivi de l'adresse de rappel (`body+url`), en
Base64 dans `x-trello-webhook`, clé : secret de l'application.

**Générateur.** Réglage `[inputs] numeric_texts` (Calendly décrit en textes des nombres que le
service attend et rend en nombres) ; borne entière hors de 64 bits écartée (Todoist, `2^64 - 1`) ;
exemple d'une liste à virgules limité aux valeurs qui tiennent dans 4 096 caractères (`opt_fields`
d'Asana).
**Corps JSON:API corrigés** (relevé sur les connecteurs du lot C7 septies) : un attribut ou une
relation obligatoire ne l'est que si `data.required` exige son conteneur, sinon l'entrée est
facultative et la contrainte conditionnelle est notée au rapport ; le conteneur laissé vide n'est
pas envoyé (`{ "$optional": … }` du gabarit, `CONNECTORS.md` §5) ; un document réduit à son `type`
et à l'`id` du chemin s'écrit sans entrée de corps. Hors d'un `PATCH`, les attributs obligatoires
le restent même quand la description oublie d'exiger `attributes` : une création sans attribut n'a
pas de sens, et le retrait d'étiquettes de Livestorm (`DELETE`) exige `title`. Effets : `ankorstore`
(`master_order_tracking_update` accepte les seuls attributs, `master_order_tracking_create`,
`brand_contact_update`, `promo_code_update`) et `livestorm` (écritures sans relation, ajout groupé
de participants) ; versions gardées ; opération `workshop_publish` ajoutée à `test_openapi`.

Points **à confirmer aux essais réels** : Calendly — identification du client dans l'échange du code (`Basic`, la
documentation cite aussi `client_id` dans le corps), forme du secret de signature ; Todoist —
portées par opération, tirées du tableau de la documentation ; ClickUp — jeton OAuth accepté en
`Bearer` (probable, la documentation ne tranche pas), tailles de page, colonnes, filtres et tris d'une vue (décrits comme des listes de textes,
remis en objets libres comme dans les exemples), noms des couleurs d'une étiquette modifiée ; Asana — poignée de main et reprise des événements.

## Décisions prises au lot C8 a, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Périmètre | Cinq services du lot C8, nommés « C8 a » ; les autres suivent sans renuméroter l'inventaire |
| Trello, authentification | Clé et jeton dans l'en-tête `Authorization`, moyen `composite_key` ; OAuth 1.0a non écrit (refus du CTO) |
| Trello, déclencheur | `events` depuis le lot F5 (HMAC-SHA1 du corps et de l'adresse) |
| Trello, opérations d'un champ | Exclues : l'opération de l'objet entier les couvre |
| Webhooks | Lecture et suppression gardées ; création et modification exclues ; secret saisi, ou reçu par la poignée de main d'Asana |
| Calendly, liens | Liens d'annulation et de report d'un invité retirés ; lien de réservation rendu par les seules créations dont il est l'objet |
| Asana, portées | Aucune exigée avant l'appel ; portées fines offertes à l'autorisation |
| Todoist, portées | Une lecture et l'ajout d'une tâche admettent deux portées : aucune exigée ; écritures et suppressions : une portée exigée |
| Adresses électroniques d'écriture | Celles d'une liste ClickUp, d'une carte ou d'un tableau Trello traitées en secrets |
| Écritures sensibles | Outre les suppressions : invitations, rôles et membres, fusions, archivages et déplacements en masse, abonnement payant |
| JSON:API, conteneur facultatif | Enfants obligatoires seulement si le conteneur l'est ; exception pour les attributs hors d'un `PATCH` ; conteneur vide omis |
| Catégories | Existantes seulement : `productivity` (Asana, ClickUp, Todoist, Trello), `calendar` (Calendly) |

## Connecteurs du lot C7 septies : webinaires et commerce de gros (JSON:API)

**Corps JSON:API dans le générateur.** Livestorm et Ankorstore parlent JSON:API
(`application/vnd.api+json`). Ce que le format déclaré et le Rust savaient déjà faire : type de
contenu écrit dans `http.headers`, réponse `application/vnd.api+json` lue comme du JSON,
paramètres à crochets (`page[...]`, `filter[...]`, `fields[...]`), `include`, suite par
`links.next` (`next_url`), `errors[]` par `json_pointer`. Il manquait trois choses au seul
générateur, sans réglage nouveau :

* **corps d'une ressource à plat** : `{ data: { type, id, attributes, relationships } }` devient
  une entrée par attribut et par relation ; l'enveloppe est écrite dans le gabarit du corps.
  `type` est fixé quand la description n'admet qu'une valeur ; `id` est lié au dernier segment du
  chemin d'un `PATCH` (JSON:API exige l'égalité), sinon c'est une entrée. Un document d'une autre
  forme (liste de ressources, union, opérations atomiques, nom partagé par un attribut et une
  relation) **garde son enveloppe**, et le rapport le dit : la mettre à plat perdrait des données
  ou demanderait une mécanique propre à chaque service ;
* **en-tête `content-type`** `application/vnd.api+json` déclaré pour ces corps (`415` sinon) ;
* **réponse entière** quand elle porte des ressources liées (`included` décrit, ou paramètre
  `include` déclaré) : réduite à `data`, elle les perdrait ; la suite des pages compte dans `/data`.

`[inputs.list_query]` accepte en plus un nom à crochets (`"page[number]"`). Limite : une entrée
facultative absente est omise du corps et `null` vaut absent, comme pour tout corps déclaré : un
attribut ne peut pas être effacé en envoyant `null`. Preuves : service `workshops` de
`test_openapi` (5 opérations, cas rejoués), essais `LotC7Septies` du générateur ; les
connecteurs dont la description est dans le dépôt sont régénérés à l'identique.

Deux connecteurs **générés** puis relus (points de `coverage.md` cochés), en version `0.1.0`.
Aucun compte créé, aucune API appelée : essais réels à l'étape finale. Un cas enregistré par
opération (plus un `404` et un `429` par service), rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c7_septies`) ; données et opérations jouées par
`tests/connectors/<id>.test.surql`. Livestorm ne déclare aucune licence : sa description n'est
**pas recopiée** (empreinte dans `coverage.md`). Celle d'Ankorstore, sous CC0 1.0, est recopiée
avec le texte de la licence (`specs/ankorstore/`) ; deux modifications y sont notées dans
`generate.toml` : chemins de l'import de produits préfixés par celui de leur serveur, exemples
semblables à un jeton, à un secret ou à une carte remplacés.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `livestorm` | 41 blocs OpenAPI des pages de la référence (`developers.livestorm.co/reference`), réunis, sans licence | Jeton d'API posé tel quel dans `Authorization` (`token_template = "{token}"`), ou OAuth 2.0 par code avec PKCE (`app.livestorm.co`) | 41 dans 7 services (compte 4 ; événements 12 ; sessions 15 ; personnes 3 ; équipe 3 ; tâches 2 ; webhooks 2), dont le « qui suis-je » `organization_whoami` écrit à la main (`GET /organization`) ; 1 exclue | 23 lectures, 18 écritures ; 13 listes par `page[number]` suivi de `/meta/next_page` ; erreurs lues dans le statut ; 5 appels par seconde ; `me_get` réservée par Livestorm à une connexion OAuth |
| `ankorstore` | OpenAPI 3.1 inscrite dans `ankorstore.github.io/api-docs/`, CC0 1.0, recopiée | OAuth 2.0 `client_credentials` (`www.ankorstore.com/oauth/token`, portée `*`), production par défaut, bac à sable au choix | 67 dans 7 services (compte 4 ; marque 15 ; catalogue 18 ; commandes 11 ; expéditions 11 ; stocks 5 ; webhooks 3), dont le « qui suis-je » `brand_whoami` écrit à la main (`GET /api/v1/brands/me`, première marque du compte) ; 58 exclues, dont 43 dépréciées | 38 lectures, 29 écritures ; listes par `links.next`, versements par décalage et total ; erreurs sur `/errors/0/code` ; 6 appels par seconde (24 000 par heure) ; déclencheur `events` |

**Secrets.** Livestorm : le lien de connexion personnel d'un participant (`connection_link`) et le
code d'accès d'un événement (`password_key`) sont retirés à toute profondeur (`output.redact`) ;
les adresses d'enregistrement (`url` de `session_recording_list` et des ressources liées de
`session_get`) aussi, ainsi que l'adresse de rappel de `webhook_list` ; `url_expires_in`, qui
règle la durée d'une adresse d'enregistrement, n'est pas une entrée ; `room_link` et
`registration_link`, pages publiques d'un événement, sont rendus. Le cas enregistré
`session_get.recordings.json` (ressources liées) prouve ce dernier retrait. Ankorstore :
`clientSecret`, `signingSecret`, `webhookUrl`, `downloadUrl`, `downloadLink` et `labelUrl` retirés
partout ; le lien de suivi public d'un colis est rendu.

**Exclusions par les réglages.** Livestorm : création d'un webhook (reçoit une adresse de rappel,
appels reçus sans signature documentée). Ankorstore (15) : codes de vérification d'une adresse
électronique (2), inscription d'une marque (3) et inscriptions extérieures (1), création et
modification d'un abonnement de webhook (2 : adresse de rappel, secret de signature rendu),
commande de test (1), réglages de la plateforme (1), téléchargement d'un export de facturation (1),
médias de la logistique (4, authentification par cookie du site).

**Déclencheurs.** `ankorstore` → `events` : webhook saisi, HMAC-SHA256 du corps dans l'en-tête
`signature`, secret affiché par Ankorstore et saisi, identifiant `/meta/event/id`, type
`/meta/event/type`. `livestorm` : aucun, ses webhooks ne sont pas signés.

Points **à confirmer aux essais réels** : Livestorm — échange du code avec PKCE (le point de jeton lit
bien un formulaire),
droits d'un jeton sans portée « identité » sur `GET /organization`, débit par palier, types de
contenu réels ; Ankorstore — portée `*`, signature reçue (hexadécimal documenté), fin des listes,
statut des opérations atomiques (`POST /api/v1/operations`), débit horaire.

## Décisions prises au lot C7 septies, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Sujet | Décision |
| :--- | :--- |
| Corps JSON:API | Mis à plat automatiquement pour une seule ressource, sans réglage ; enveloppe gardée pour toute autre forme |
| `id` d'un `PATCH` | Lié au segment du chemin, jamais demandé deux fois |
| Réponse à ressources liées | Rendue entière dès que `included` est décrit ou que `include` est un paramètre |
| Livestorm, adresses publiques | `room_link` et `registration_link` rendus ; lien personnel, code d'accès et enregistrements retirés |
| Livestorm, webhooks | Lecture et suppression gardées, création exclue, aucun déclencheur |
| Ankorstore, « qui suis-je » | Première marque du compte, identifiant et nom seulement ; plusieurs marques possibles pour un même compte |
| Ankorstore, périmètre | `POST /api/v1/orders/{order}/shipping-quotes` gardé en écriture (il crée un devis) |
| Ankorstore, étiquettes | `labelUrl` retiré : l'étiquette d'un colis se télécharge sur le site jusqu'au transfert d'un fichier par Rust |
| Catégories | Existantes seulement : `events` et `marketing` (Livestorm), `ecommerce` (Ankorstore) |

## Connecteurs du lot C7 sexies : prospection et recherche

Deux connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c7_sexies`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits à la
relecture ; noms et descriptions dans `seeds/connect_i18n.surql` (catégories existantes `crm`,
`marketing` et `developer`). La description de lemlist ne porte aucune licence : elle n'est
**pas recopiée** (`[source] download`, empreinte dans `coverage.md`) ; celles d'Algolia, sous
licence MIT, sont recopiées sans modification avec le texte de la licence
(`specs/algolia/`). Chaque connecteur a une opération d'essai appelable sans entrée ; `lemlist`
a un « qui suis-je » (`team_whoami`, écrite à la main : équipe de la clé) ; `algolia`, sans
OAuth, n'en a pas ; aucun déclencheur. **Aucun** moyen d'authentification ni format déclaré
nouveau, aucun code Rust d'exécution changé ; deux changements du générateur, sans effet sur
les autres connecteurs : `[inputs.body_omitted]` (propriété du corps d'une opération jamais
reprise : adresse de rappel d'une étape de séquence de lemlist) et le cas enregistré d'un moyen
`composite_key` (parties saisies et en-têtes composés attendus, Algolia).

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `lemlist` | OpenAPI 3.0 « lemlist API » 1.0.0 (`developer.lemlist.com/api-reference/openapi/v2.json`, 279 opérations), sans licence | Clé d'API en `Basic`, nom d'utilisateur vide et clé en mot de passe (moyen `basic` : `{ username: "", password: <clé> }`) | 205 dans 14 services, dont le « qui suis-je » `team_whoami` écrit à la main (campagnes 34 ; séquences et étapes 17 ; prospects 19 ; contacts 13 ; entreprises 11 ; boîte de réception 13 ; activités et tâches 8 ; désabonnements 8 ; équipe, utilisateurs et réglages d'envoi 22 ; gabarits 5 ; enrichissement 10 ; agents de signaux 15 ; base de prospection 14 ; délivrabilité 16) ; 75 exclues de la génération, dont 9 dépréciées | 89 lectures dont 4 `POST` qui ne font que lire ; 21 listes par décalage (`offset` ou `skip`, `offset_limit`) ou par page (`page_number`), avec le total rendu quand lemlist le donne ; 29 écritures dont le refus est rendu dans un `2xx` (style `success_code`) ; les autres erreurs lues dans le statut HTTP ; débit déclaré de 10 appels par seconde (20 par 2 secondes par clé chez lemlist) |
| `algolia` | OpenAPI 3.0 des API Search et Recommend (`specs/bundled/search.yml` et `recommend.yml` du dépôt public `algolia/api-clients-automation`), licence MIT, recopiées | Identifiant de l'application et clé d'API en deux en-têtes `x-algolia-application-id` et `x-algolia-api-key` (moyen `composite_key`) ; adresse `https://{app_id}.algolia.net`, étiquette d'adresse `app_id` (identifiant en minuscules) | 44 dans 7 services (recherche 4 ; enregistrements 9 ; index, réglages et tâches 8 ; synonymes 6 ; règles 6 ; dictionnaires 5 ; recommandations 6) ; 40 exclues, dont 9 dépréciées | 21 lectures dont 10 `POST` qui ne font que lire ; aucune pagination déclarée (les pages se demandent dans le corps : `page`, `hitsPerPage`, `cursor`), réponses de recherche rendues entières ; écritures asynchrones (un `2xx` rend un `taskID`, suivi par `index_task_get`) ; erreurs lues dans le statut HTTP ; débit non publié |

**Relecture « un secret ne passe jamais par une opération »** : pour chaque opération gardée,
toutes les propriétés des entrées (paramètres et corps, objets imbriqués compris) et des
réponses `2xx` décrites ont été cherchées, à toute profondeur, sur `key`, `token`, `secret`,
`passw`, `credential`, `auth`, `sign`, `url`, `webhook`, `code`, `hook`, puis chaque
correspondance relue dans la description. Exclues pour cette raison : lemlist — les
3 opérations des webhooks (la création reçoit le secret de signature, la liste rend les
adresses de rappel), `GET /team` (rend les webhooks de l'équipe : remplacée par `team_whoami`,
qui ne rend que l'identifiant et le nom), les 3 opérations des comptes d'envoi (mots de passe
SMTP et IMAP), les 2 de la connexion d'un fournisseur d'enrichissement (clé d'API du
fournisseur), les 3 de l'export des statistiques d'une campagne (jeton de téléchargement et
adresse signée), les 3 des appels (adresses signées de l'enregistrement et de la
transcription), la création, la lecture et la modification d'un brouillon (adresses signées
des pièces jointes) ; Algolia — les 6 opérations des clés d'API (`/1/keys` : clé rendue ou
reçue dans le chemin), le journal des requêtes (`GET /1/logs` : en-têtes, corps et adresses IP
des appelants), les 3 méthodes des bibliothèques clientes qui reçoivent ou rendent une clé.
**Adresses de rappel non reprises** dans des opérations gardées de lemlist : paramètre
`webhookUrl` des enrichissements (`[inputs] query_omitted` ; le résultat se lit par
`enrichment_get`) et propriété `url` d'une étape de séquence (`[inputs.body_omitted]` : une
étape de type `api` ne se crée donc pas par le connecteur). Correspondances gardées après
relecture : adresses publiques (profils LinkedIn, sites, logos), `leadUrl` (adresse de l'API
sans jeton), codes de diagnostic, identifiants nommés `key` (branches, statuts), signatures de
courriel (texte), `userToken` d'Algolia (identifiant pseudonyme d'un visiteur pour les
statistiques, pas un moyen d'accès).

**Refus rendus dans une réponse 2xx** (lemlist ; Algolia n'en a pas : un lot échoue en entier
en `4xx`) : 29 écritures déclarent le style `success_code` — `ok` faux (15 : envois de la
boîte de réception, suppressions d'étape, de branche, d'essai A/B et de transcription, mise
en route et import de prospects, étiquettes d'une conversation, échauffement), `success` faux
(11 : contacts, entreprises et champs du CRM, brouillon supprimé), signal extérieur ignoré
(`status` autre que `processed`), limites d'envoi dont un compte au moins a échoué (`failed`
autre que 0 ; les comptes réussis sont modifiés), prospect resté en pause après une reprise
(`isPaused` vrai) — rendues en `CONNECT_REMOTE_REJECTED`, jamais reprises. `campaign_step_skip`
n'en est pas (`skipped` faux : étape déjà passée, rien à faire). Les opérations dont le `2xx`
porte **un résultat par élément** sans résultat d'ensemble sont exclues (invitations de
l'équipe, enrichissement en masse, recherche de contacts par entreprise, étape passée pour
plusieurs prospects, fusions par lots) : besoin signalé (ROADMAP).

Autres exclusions : lemlist — achat de noms de domaine et de boîtes (6, facturation du
compte), vues et tableaux de bord de l'application (17), doublons (5, bêta fermée), exports en
fichier CSV (5 ; les listes JSON équivalentes sont gardées, sauf celle des contacts désabonnés), variables personnalisées d'un
prospect (3 : paramètres de requête à noms libres, qu'aucune liaison déclarée ne porte),
2 opérations en bêta sans réponse décrite, `DELETE /campaigns/{campaignId}/leads/` (aucun
prospect désigné par la description), 9 opérations dépréciées et l'envoi d'un message vocal
(multipart) ; Algolia — sources IP autorisées (4, sécurité du compte), 4 requêtes libres et
13 autres méthodes des bibliothèques clientes (`x-helper`, pas des points de l'API),
9 opérations dépréciées (grappes multi-applications). **Périmètre d'Algolia** : API Search et
Recommend, servies par le même hôte de l'application ; les API Analytics, A/B Testing,
Insights, Query Suggestions, Personalization, Ingestion, Monitoring et Composition (autres
hôtes ou régions) sont reportées.

Sorties et listes relues une à une : lemlist — 4 lectures d'un objet que le générateur
réduisait à un tableau interne rendues entières (`campaign_check_list`, `campaign_stats_get`,
`step_ab_test_get`, `user_sending_settings_get`), 4 réponses gardées entières pour ne rien
perdre (`signal_agent_history_list`, recherches de la base de prospection, statistiques de
plusieurs campagnes et leurs erreurs par campagne), tableau désigné pour 2 listes
(`inbox_message_list`, `deliverability_incident_list`), 6 paginations écrites (décalage `skip`
que le générateur ne reconnaît pas, totaux) ; export des prospects d'une campagne demandé en
JSON par défaut ; Algolia — recherches de synonymes, de règles, de dictionnaire et de valeurs
de facette et liste des index rendues entières (`nbHits`, `nbPages`).

Écritures marquées sensibles : toutes les suppressions, et en plus — lemlist (28 nommées) :
envois de la boîte de réception (courriel, LinkedIn, WhatsApp, SMS), démarrage d'une campagne,
création et import de prospects, enrichissements et signaux facturés en crédits, écritures
dans le CRM relié, désabonnements, étape passée, limites d'envoi ; Algolia (12 nommées) :
lots d'enregistrements, de règles, de synonymes et de dictionnaire, vidages, copie ou
déplacement d'un index, réglages d'un index, suppression par filtre.

Points **à confirmer aux essais réels** : lemlist — `Basic` à nom d'utilisateur vide (accepté
par la route de création d'une connexion et par le moyen `basic` à la lecture du code, non
exercé par un essai), barre oblique finale de `/campaigns/{id}/leads/` et de
`/campaigns/{id}/schedules/` (gardée comme la description l'écrit, `[paths] trailing_slash`), forme de `campaign_list` (tableau, ou objet avec
`version=v2`), fin des listes sans total, débit, `lead_resume` (réponse en tableau, pointeur
`/0/isPaused`) ; Algolia — identifiant de l'application en minuscules dans l'hôte, segment
littéral `*` des chemins (`/1/indexes/*/queries`), hôtes de repli `-dsn` et `-1` à `-3` non
déclarés, débit. Textes sans longueur déclarée bornés à 4 096 caractères par le générateur
(message d'un courriel de lemlist), comme aux lots précédents.

## Décisions prises au lot C7 sexies, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Point | Décision |
| :--- | :--- |
| Périmètre du lot | Deux connecteurs livrés (lemlist, Algolia), les deux reportés du lot C7 quinquies |
| Catégories | Aucune catégorie nouvelle : `crm` et `marketing` (lemlist), `developer` (Algolia) |
| Générateur, `[inputs.body_omitted]` | Propriétés de premier niveau du corps d'une opération jamais reprises (`"MÉTHODE /chemin" = ["propriété"]`), ni en entrée, ni dans le corps, ni dans le cas ; schéma partagé intact ; propriété absente ou exigée, opération inconnue ou sans corps objet refusées ; essai unitaire ; aucun autre connecteur concerné |
| Générateur, cas d'une clé composée | Cas d'un moyen `composite_key` (`[cases] auth`) : parties fictives `credentials.parts` et en-têtes composés attendus dans la requête ; essai unitaire ; aucun connecteur livré n'avait de cas généré pour ce moyen |
| lemlist, moyen | `basic` à nom d'utilisateur vide, sans format nouveau (à confirmer aux essais réels) |
| lemlist, « qui suis-je » | `team_whoami` écrite à la main (identifiant et nom de l'équipe) ; `GET /team` générée exclue (adresses de rappel des webhooks) |
| lemlist, adresses de rappel | `webhookUrl` des enrichissements et `url` d'une étape de séquence non reprises : lemlist y enverrait des données hors de Lyxal, et l'adresse peut porter des identifiants |
| lemlist, refus dans un 2xx | 29 écritures en `success_code` ; opérations à résultat par élément exclues plutôt qu'annoncées réussies |
| lemlist, variables d'un prospect | 3 opérations exclues : paramètres de requête à noms libres, aucune liaison déclarée |
| lemlist, téléphone | Entrées `phone` en texte libre (`[inputs] plain`) : l'exemple de lemlist (« +33 123456789 ») est refusé par la règle `phone` du Core |
| lemlist, barre oblique finale | Gardée pour les deux chemins que la description écrit avec elle (`[paths] trailing_slash`, `http.trailing_slash` de trois opérations) |
| lemlist, export des prospects | `format` à `json` par défaut ; un appelant qui demande `csv` reçoit un texte |
| lemlist, achats et affichage | Achat de noms de domaine et de boîtes, vues et tableaux de bord exclus (hors du périmètre) |
| Algolia, périmètre | API Search et Recommend (même hôte) ; les autres API reportées |
| Algolia, adresse | Étiquette `app_id` (source `config`, `^[a-z0-9]{4,32}$`), suffixe d'hôte `algolia.net` ; l'identifiant est aussi une partie de la clé composée (en-tête) |
| Algolia, clés et journal | Clés d'API, journal des requêtes et sources IP autorisées exclus |
| Algolia, corps libres | Recherches et enregistrements à corps libre (`input.body`), bornés à 65 536 octets ; pages demandées dans le corps par l'appelant |
| Exemples des cas | Noms, adresses et identifiants de messages d'exemple remplacés (`[cases.replace]` : 11 textes pour lemlist, 7 pour Algolia) |
| Signalé, rien d'écrit | Lecture d'un résultat par élément dans un `2xx` ; paramètres de requête à noms libres ; pagination par un numéro de page ou un curseur porté dans le corps |

## Connecteurs du lot C7 quinquies : relation client et communication

Trois connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c7_quinquies`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits à la
relecture ; noms et descriptions dans `seeds/connect_i18n.surql` (catégories existantes
`marketing`, `communication` et `email`). Aucune des trois descriptions ne porte de licence
ouverte : elles ne sont **pas recopiées** (`[source] download`, empreinte dans `coverage.md`).
Chaque connecteur a une opération d'essai appelable sans entrée ; `front` a un « qui suis-je »
(`me_whoami`, écrite à la main : `GET /me` rend l'entreprise du jeton, compte extérieur d'une
connexion OAuth 2.0, dont le point de jeton ne rend aucun identifiant de compte) ; `agorapulse`
et `mailjet`, sans OAuth, n'en ont pas ; aucun déclencheur. L'envoi `email_send` de Mailjet
(Send API v3.1) lit sa réponse par une fonction propre : Mailjet traite chaque message d'un lot
à part et rend un statut par message (`Messages[*].Status`), messages acceptés et refusés
mêlés dans un `2xx` ou un `400` ; un message d'un autre statut que `success` rend
`CONNECT_REMOTE_REJECTED` (jamais repris) avec `{ status, accepted, refused, provider_code }`,
sans adresse, nom ni libellé d'erreur. **Aucun** moyen d'authentification ni format déclaré nouveau, aucun code Rust
d'exécution changé ; quatre changements du générateur, sans effet sur les autres connecteurs
(un paramètre de chemin sans schéma est lu comme un texte, Agorapulse) :
`[inputs.list_query]` (paramètres de liste documentés mais non déclarés par la description,
Mailjet), `[inputs] skip_binary` (contenus binaires d'un corps JSON non repris, Front) et la
forme du cas d'une liste dont la sortie est déclarée par les réglages (corrections ci-dessous).

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `agorapulse` | OpenAPI 3.0 « Agorapulse Open API » (`api.agorapulse.com/docs/open-api.yml`), sans licence | Clé d'API dans l'en-tête `x-api-key` (moyen `api_key_header`) | 43 dans 5 services (organisations, espaces et profils 5 ; rapports 7 ; publications et notes de calendrier 5 ; boîte de réception 20 ; veille 6) ; 3 exclues | 24 lectures dont 1 `POST` qui ne fait que lire (calcul d'un jeu de mesures) ; 3 listes par le curseur `offset` (`cursor_param`) ; erreurs lues dans le statut HTTP ; débit non publié |
| `mailjet` | OpenAPI 3.1 « Mailjet API » 1.0.0 (`dev.mailjet.com/_bundle/openapi/openapi-mailjet.yaml`), sans licence | Clé d'API et clé secrète en `Basic` (moyen `basic`) | 101 dans 8 services, dont `email_send` écrite à la main (requête déclarée, réponse propre) (envoi 2 ; messages et événements 10 ; statistiques 12 ; contacts, listes, propriétés et segments 38 ; gabarits 8 ; campagnes 16 ; expéditeurs et domaines 11 ; compte 4) ; 53 exclues de la génération, dont 29 dépréciées et l'envoi v3.1 écrit à la main | 54 lectures ; 26 listes `{ Count, Data, Total }` par le décalage `Offset` (`offset_limit`), paramètres `Limit`, `Offset` et `Sort` ajoutés par `[inputs.list_query]` ; erreurs lues dans le statut HTTP, et dans le statut de chaque message pour `email_send` ; débit non déclaré |
| `front` | OpenAPI 3.0 « Core API » 1.0.0 du dépôt public `frontapp/front-api-specs` (`core-api/core-api.json`), dépôt sans fichier de licence | Jeton d'API en `Bearer` (moyen `bearer`), ou OAuth 2.0 par code (client en `Basic` au point de jeton `app.frontapp.com/oauth/token`, sans PKCE ni portée demandée) | 227 dans 12 services, dont le « qui suis-je » `me_whoami` écrit à la main (conversations, commentaires, liens et statuts 33 ; messages et brouillons 12 ; contacts, notes et listes 25 ; comptes 8 ; boîtes et canaux 18 ; base de connaissances 26 ; gabarits, dossiers et signatures 29 ; équipe 24 ; permanences et absences 16 ; étiquettes, champs, règles et vues 31 ; rapports 2 ; événements 3) ; 21 exclues, dont 11 dépréciées | 113 lectures ; 80 listes `{ _pagination, _results }` par l'adresse `_pagination.next` (`next_url`), rendue sous l'hôte de l'entreprise (`<entreprise>.api.frontapp.com`, suffixe d'hôte déclaré) ; erreurs lues dans le statut HTTP ; débit déclaré de 1 appel par seconde (premier palier de Front : 50 par minute, `429` et `Retry-After` au-delà) |

Opérations **exclues parce qu'un secret y passerait** (entrées, objets imbriqués compris, et
réponses décrites cherchées champ par champ sur `key`, `token`, `secret`, `password`, `code`,
`url`, `credential`, `auth`, `sign`, `webhook`, puis relues) : Agorapulse — création d'un média
(rend une adresse de téléversement signée `uploadUrl` et ses en-têtes) et lecture de son état ;
Mailjet — les 4 opérations des clés d'API (`SecretKey` rendue), les 5 opérations des webhooks
(`eventcallbackurl`) et les 5 de la Parse API (`parseroute`) dont l'adresse de rappel peut
porter des identifiants (`https://identifiant:mot-de-passe@…`), les 2 lectures des
enregistrements DNS d'un domaine (jeton de propriété `OwnerShipToken` ; la vérification
`dns_check`, qui ne le rend pas, est gardée), les 2 lectures des demandes d'inscription (clé de
confirmation `SignupKey`), la lecture d'une vérification de liste (adresse de téléchargement
`ResponseURL`) ; Front — création d'un canal (identifiants `settings.credentials` et
`settings.auth_token` en entrée) et modification d'un canal (adresse de rappel
`settings.webhook_url`), les 2 opérations des exports d'activité (adresse de téléchargement
`url`).

**Opérations facturées et fichiers** : Mailjet — vérification des adresses d'une liste
(facturée, et lue par une adresse de téléchargement) exclue ; import CSV exclu (3 opérations :
le fichier se téléverse par l'API DATA en `text/plain`, hors d'un connecteur) ; Front — les
5 téléchargements d'une pièce jointe exclus (contenu binaire de 25 Mo au plus, au-delà de la
limite des réponses), pièces jointes et avatar **non repris** en entrée (Front ne les accepte
qu'en `multipart/form-data` : `[inputs] skip_binary`) ; Agorapulse — médias
exclus (ci-dessus), une publication ne peut donc porter qu'un média déjà connu du service.
Aucune opération d'achat dans ces trois API.

Autres exclusions : Agorapulse — 1 opération dépréciée (`simple-drafts`) ; Mailjet —
29 opérations dépréciées (`newsletter`, statistiques anciennes) ; Front — 11 opérations
dépréciées (groupes de contacts, `GET /custom_fields`, boîtes d'un membre) et la dernière
opération des groupes de contacts que la description ne marque pas.

Écritures marquées sensibles : toutes les suppressions, et en plus — Agorapulse (5 nommées) :
réponse publiée au nom d'un profil, masquage d'un élément, activation et désactivation d'une
règle de modération ; Mailjet (15, dont `email_send` écrite à la main, nommée par les réglages
et non par le rapport) : envoi de courriels (Send API v3.1 et v3), envoi, essai et
programmation d'une campagne, changements en masse des contacts (compte ou liste), import d'une
liste dans une autre, abonnements d'un contact, suppression définitive d'un contact (RGPD),
création et validation d'un expéditeur, modification de l'utilisateur ; Front (11) : message
envoyé par un canal, réponse dans une conversation, message reçu ou importé au nom d'un tiers,
fusion de contacts, accès donnés à une boîte, à une équipe ou à un groupe, modification d'un
membre.

Points **à confirmer aux essais réels** : Agorapulse — essai `organization_list`, suite des
listes de la boîte de réception et de la veille par `offset` (curseur rendu dans la réponse),
forme des corps d'erreur, débit ; Mailjet — paramètres `Limit` (10 par défaut, 1 000 au plus),
`Offset` et `Sort` sur chacune des 25 listes où le générateur les ajoute (la description ne les
déclare que pour une liste), fin des listes (une page vide est demandée quand `limit` n'est pas
donné), corps d'erreur des deux générations de l'API, débit, région des États-Unis
(`api.us.mailjet.com`, non déclarée) ; Front — adresses des pages suivantes sous
`<entreprise>.api.frontapp.com` (suffixe déclaré `api.frontapp.com`), réponse du point de jeton
OAuth 2.0 (`expires_at` au lieu de `expires_in` : durée d'une heure à lire, sinon le jeton est
renouvelé après un `401`), jeton de renouvellement de six mois, débit par palier (50 par minute
au premier, 120 pour une application OAuth), limites de rafale par route. Textes sans longueur
déclarée bornés à 4 096 caractères par le générateur (corps HTML d'un courriel ou d'un message),
comme aux lots précédents (Brevo) : limite à lever dans un lot du générateur.

Services étudiés au lot C7 quinquies **reportés** (ROADMAP, « Compléments du lot C7 quinquies »), avec leur raison :

| Service | Raison du report |
| :--- | :--- |
| Agorapulse, compléments | Médias d'une publication (adresse de téléversement signée : chemin Rust à écrire) ; webhooks `PUBLISHING_POST` et `INBOX_ITEM` (signature HMAC-SHA256 dans `X-Hook-Signature`, vérifiable par la vérification `hmac` existante) : la description ne décrit aucun point d'abonnement, déclencheur à écrire quand la forme est connue |
| Mailjet, compléments | Webhooks d'événements (`eventcallbackurl`) : abonnement à tenir en Rust comme `brevo_webhook` (adresse de rappel portant le secret) ; Parse API ; Content API (`openapi-passport.yaml` : gabarits et images, jetons d'accès à exclure, envois multipart) ; API SMS (autre hôte, jeton Bearer) ; import CSV (API DATA) ; vérification de liste ; région des États-Unis en étiquette d'adresse ; déclencheurs par interrogation (`message_list`, `contact_list`) |
| Front, compléments | Pièces jointes (multipart) et téléchargements binaires ; exports d'activité ; création et modification d'un canal ; API des canaux d'application (`channel-api`) et des modules d'extension ; webhooks d'application et de règle (signature `X-Front-Signature`) ; déclencheur par interrogation des événements (`event_list`) |

## Corrections du lot C7 quinquies aux connecteurs du lot C7 quater

Deux défauts relevés à la revue du lot C7 quater, corrigés par les réglages (`generate.toml`)
des trois connecteurs, régénérés depuis leurs descriptions retéléchargées (empreintes
**inchangées** : aucune description n'a changé en ligne). Versions gardées en `0.1.0`
(pré-production, connecteurs jamais livrés) ; nombres d'opérations inchangés (331, 225, 164).

| Connecteur | Opération | Défaut | Correction |
| :--- | :--- | :--- | :--- |
| `scaleway` | `dns_zone_version_record_list` | Pagination déclarée sans sortie : aucune liste d'éléments, donc jamais de page suivante | Sortie `/records` (`[output.operations]`) |
| `scaleway` | `billing_invoice_export` | Pagination déclarée sur un fichier `{ name, content_type, content }` | Pagination retirée (`[pagination.operations]` `none`) |
| `scaleway` | `vpc_acl_rule_list` | Sortie réduite à `/rules` : `default_policy` perdu | Réponse entière |
| `infomaniak` | `mail_hosting_list`, `domain_zone_list`, `account_user_list` | Pagination déclarée sans sortie (la description déclare `data` booléen, absent ou objet) | Sortie `/data` (`[output.operations]`) ; forme à confirmer aux essais réels |
| `ovhcloud` | `vps_service_info_get`, `domain_service_info_get`, `zone_service_info_get`, `zone_option_service_info_get` | Sortie réduite au tableau interne `/possibleRenewPeriod` | Réponse entière |
| `ovhcloud` | `domain_claim_notice_get` (`/claims`), `domain_extension_registry_configuration_get` (`/orderMessages`), `vps_disk_monitoring_get` (`/values`, unité perdue), `vps_migration_get` (`/availablePlans`) | Même défaut, trouvé à la recherche | Réponse entière |

Cause : deux heuristiques du générateur, corrigées depuis (« Corrections des connecteurs livrés
(lot F3) ») : le générateur rend désormais ces réponses entières sans réglage, et refuse une
pagination sans liste d'éléments désignée.

## Décisions prises au lot C7 quinquies, absentes du plan (validées par le CTO le 2026-12-24 (délégation))

| Point | Décision |
| :--- | :--- |
| Périmètre du lot | Trois connecteurs livrés (Agorapulse, Mailjet, Front) sur dix services étudiés ; Mention est livré au lot P13, Aircall et Crisp sont livrés au lot P2, Batch au lot P12, Livestorm est livré au lot C7 septies, lemlist et Algolia au lot C7 sexies |
| Catégories | Aucune catégorie nouvelle : `marketing` et `communication` (Agorapulse), `email` et `marketing` (Mailjet), `communication` (Front) |
| Corrections du lot C7 quater | Faites par les réglages des trois connecteurs, versions gardées en `0.1.0` ; heuristiques du générateur corrigées dans un lot propre (lot F3) |
| Générateur, cas d'une liste déclarée | Quand `[output.operations]` déclare le pointeur d'une liste paginée et que l'exemple de réponse n'y porte pas une liste (Infomaniak : `data` booléen), le cas enregistré y met une liste (l'objet d'exemple, sinon vide), noté dans le rapport ; essai unitaire ; aucun autre connecteur concerné |
| Générateur, `[inputs.list_query]` | Paramètres de requête ajoutés aux `GET` dont le chemin finit par un segment littéral, sauf paramètre déjà déclaré et opération dite sans pagination (`[pagination.operations]` `none`) ; nombre d'ajouts noté dans le rapport ; essais unitaires |
| Générateur, `[inputs] skip_binary` | Propriété de corps au format `binary` (ou liste de `binary`) non reprise en entrée, à tout niveau ; essai unitaire |
| Agorapulse, médias | Création d'un média exclue : la réponse porte une adresse de téléversement signée et ses en-têtes |
| Générateur, paramètre de chemin sans schéma | Un paramètre de chemin déclaré sans schéma ni contenu (`profileUid` de `pinterest_board_list` d'Agorapulse) est lu comme un texte, noté dans le rapport ; sans cela l'entrée n'admettait qu'un objet, refusé dans un chemin (défaut trouvé au rejeu du cas) ; essai unitaire ; aucun connecteur livré concerné |
| Agorapulse, paramètre `v` | Version de l'API en paramètre de requête non reprise (`[inputs] query_omitted`) : valeur par défaut du service |
| Mailjet, périmètre | API de courriel seule (v3, v3.1 et suppression RGPD v4) ; Content API, SMS et Parse API reportés |
| Mailjet, adresses de rappel | Webhooks et Parse API exclus en entier (lectures, écritures et suppressions) : l'adresse de rappel peut porter des identifiants dans sa partie `identifiant:mot-de-passe@` |
| Mailjet, jeton de propriété DNS | Lectures `dns` exclues par prudence (`OwnerShipToken`, valeur publiée dans le DNS du domaine mais nommée jeton) ; `dns_check` gardée |
| Mailjet, clé d'inscription | Demandes d'inscription exclues (`SignupKey` : clé de confirmation envoyée au contact) |
| Mailjet, vérification de liste | Exclue : facturée, et son résultat se lit par une adresse de téléchargement |
| Mailjet, lectures uniques | `profile_get`, `user_get`, contenu d'un gabarit et d'un brouillon, programmation et état d'un brouillon : réponse entière, sans page ni paramètres de liste |
| Mailjet, noms | Noms stables écrits à la relecture (`contact_property_*` pour `contactmetadata`, `segment_*` pour `contactfilter`, `contact_list_*` pour `contactslist`, `email_send` et `email_send_v3`) |
| Front, moyens | Jeton d'API et OAuth 2.0 par code, adresses prises dans la **documentation publique** de Front (la description ne déclare que `bearer`) |
| Front, hôtes | Suffixe d'hôte `api.frontapp.com` déclaré : les adresses des pages suivantes sont rendues sous l'hôte de l'entreprise ; le jeton n'est envoyé qu'à ces hôtes de Front |
| Front, binaires | Pièces jointes et avatar non repris en entrée ; téléchargements exclus (25 Mo, au-delà de la limite des réponses de 4 Mio) |
| Front, canaux | Création et modification d'un canal exclues (identifiants et adresse de rappel) ; lecture, liste et validation gardées |
| Front, recherche | `conversation_search` (chemin terminé par la requête) déclarée liste paginée par les réglages |
| Front, noms | Noms stables écrits à la relecture (`…_add` pour un rattachement, `…_create` pour une création sous une ressource) |
| Exemples des cas | Adresses, noms et identifiants d'exemple remplacés (`[cases.replace]` : 10 textes pour Mailjet, 27 pour Front, dont les jetons de page, les empreintes d'exemple et une fin de ligne finale que le nettoyage de l'entrée retire) |
| Signalé, rien d'écrit | Téléversement par adresse signée (Agorapulse) ; abonnement de webhook à adresse de rappel (Mailjet) ; limite de 4 096 caractères des textes sans longueur déclarée ; heuristiques de sortie et de pagination du générateur |

## Connecteurs du lot C7 quater : hébergeurs français

Trois connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c7_quater`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits à la
relecture ; noms, descriptions et catégorie `hosting` dans `seeds/connect_i18n.surql`. Aucune
des descriptions n'est **recopiée** dans le dépôt (empreinte dans `coverage.md`) : celles de
Scaleway et d'OVHcloud ne déclarent aucune licence, celle d'Infomaniak déclare « MIT License »
mais l'adresse de licence qu'elle donne répond `404` (texte introuvable, recopie écartée par
prudence). Chaque connecteur a une opération d'essai appelable sans entrée ; aucun n'a de « qui
suis-je » ni de déclencheur. **Aucun** moyen d'authentification ni format déclaré nouveau ; deux
changements du générateur, demandés par la description d'Infomaniak : le schéma écrit à côté de
la référence d'un paramètre complète celui du paramètre référencé au lieu de le remplacer, et
les valeurs admises d'un texte écrites avec leurs guillemets les perdent. Ces connecteurs
sont **indépendants de `lyxal_infra`**, qui pilote le DNS et le DNS inverse de l'installation
chez Scaleway par son propre adaptateur : rien n'y est changé.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `scaleway` | 13 descriptions OpenAPI 3.1 par produit de la référence de Scaleway (`www.scaleway.com/en/developers/api/`), sans licence, réunies sous `api.scaleway.com` | Clé secrète d'une clé d'API dans l'en-tête `X-Auth-Token` (moyen `api_key_header`) | 331 dans 13 services (facturation 9 ; stockage bloc 13 ; bases de données gérées 44 ; DNS 16 ; IAM 45 ; IPAM 9 ; Kubernetes 30 ; répartiteurs de charge 55 ; catalogue d'images 8 ; passerelles publiques 27 ; registre de conteneurs 12 ; courriels transactionnels 28 ; VPC 35) ; 62 exclues | 138 lectures ; zone ou région en entrée de chaque opération (liste fermée) ; 72 listes par pages `page` / `page_size` ; erreurs lues dans le statut HTTP ; débit non publié |
| `infomaniak` | OpenAPI 3.1.0 « API Reference - Developer tools » 1.0.0 (`developer.infomaniak.com/openapi.json`, 1 661 opérations), « MIT License » déclarée, texte introuvable | Jeton d'API en `Bearer` (moyen `bearer`) | 225 dans 8 services (compte, équipes et profil 36 ; référentiels 14 ; noms de domaine 18 ; zones DNS 12 ; service de courrier 53 ; hébergement web 2 ; Public Cloud 75 ; Swiss Backup 15) ; 1 436 exclues, dont 1 400 hors du périmètre `[scope]` | 121 lectures dont 2 `POST` qui ne font que lire (disponibilité d'un nom, recherche d'attributions) ; 32 listes par pages `page` / `per_page` ; erreurs lues dans `/error/code` ; débit déclaré de 1 appel par seconde (60 par minute) ; motif du nom d'un enregistrement DNS réécrit sans anticipation |
| `ovhcloud` | Descriptions OpenAPI 3.0 des API `domain`, `vps` et `me` de l'API v1, point d'accès Europe (`eu.api.ovh.com/v1`), sans licence | Compte de service OAuth 2.0 `client_credentials` (point de jeton `www.ovh.com/auth/oauth2/token`, identifiants dans le corps, portée `all`) ; **aucune** signature propre des requêtes | 164 dans 4 services (compte : `GET /me` seul ; noms de domaine 52 ; zones DNS 48 ; VPS 63) ; 427 exclues, dont 392 de l'API `me` hors périmètre et 22 dépréciées | 91 lectures ; listes rendues entières (tableaux d'identifiants, aucune pagination) ; erreurs lues dans le statut HTTP ; débit non publié |

Opérations **exclues parce qu'un secret y passerait** (entrées et réponses décrites cherchées sur
`password`, `secret`, `token`, `key`, `credential`, `kubeconfig`, `download_url`, `certificate`,
puis relues service par service) : Scaleway — clés d'API d'IAM (clé secrète rendue ; les six
opérations, suppression comprise), jetons de session (JWT), jetons SCIM et fédération SAML,
second facteur et codes de secours, liaison de comptes, création d'un membre et changement de
mot de passe (mot de passe en entrée), kubeconfig d'un cluster et renouvellement de son jeton
d'administration, données utilisateur (cloud-init) des groupes de nœuds en lecture, clé TSIG et
certificats TLS d'une zone DNS (clé privée rendue), import d'une zone depuis un autre
fournisseur ou une source AXFR (jeton ou clé en entrée), création d'une instance de base de
données et de ses utilisateurs (mot de passe en entrée), sauvegardes exportées et journaux d'une
base (adresse de téléchargement signée rendue), certificat importé d'un répartiteur de charge
(clé privée en entrée), code de coupon ; Infomaniak — mots de passe d'application, changement de
mot de passe du profil et d'une boîte rattachée, utilisateurs OpenStack créés ou modifiés avec
leur mot de passe (les variantes par invitation sont gardées), fichier d'authentification
OpenStack, identifiants S3, kubeconfig, mot de passe d'administrateur et réinitialisation du mot
de passe d'une base, journaux d'une base, jetons de réinitialisation de Swiss Backup,
configuration rclone, sites d'un hébergement web (mot de passe de la base des applications et
mot de passe MQTT rendus), jeton de vérification d'un contact ; OVHcloud — code d'autorisation
de transfert d'un nom de domaine (`authInfo`, rendu ou reçu en entrée), identifiants DynHost (création et changement de
mot de passe), fichiers SMD (jeton signé d'une marque déposée), jetons de résiliation
(`confirmTermination`), adresse de la console d'un VPS, adresse de téléchargement signée d'un
instantané, mot de passe du FTP de sauvegarde.

**Achats et commandes facturées exclus** : Infomaniak — achat et transfert d'un nom de domaine
(4 opérations) ; OVHcloud — `POST /domain/order/create` ; Scaleway — aucune opération de
commande dans le périmètre (créer une ressource facturée à l'usage — volume, cluster, base,
répartiteur, passerelle — est une écriture marquée sensible).

Autres exclusions : Scaleway — 2 opérations dépréciées, `POST /iam/v1alpha1/check-permissions`
(sans résumé ni description) ; Infomaniak — 5 opérations dépréciées, téléversement d'un avatar
et d'une pièce justificative (fichier encodé dans le corps), `PUT` d'une boîte (même mise à jour
que `PATCH`), conversion de médias du Public Cloud (40) et invitations d'utilisateurs (18),
reste de l'API hors périmètre (1 342 : kDrive, kChat, kMeet, lettres d'information, billetterie,
vidéo et radio, IA, URL courtes, filtres, signatures et accès du courrier…) ; OVHcloud —
22 opérations dépréciées, API `me` hors `GET /me` (392 : facturation, identités, clés d'API,
clés SSH…).

Écritures marquées sensibles : toutes les suppressions, et en plus — Scaleway (52 nommées) :
créations de ressources facturées, remplacement des enregistrements d'une zone et de ses
serveurs de noms, restauration d'une version de zone, règles et politiques d'IAM, verrouillage
d'un utilisateur, listes de contrôle d'accès, mises à niveau et redémarrages, envoi d'un
courriel transactionnel ; Infomaniak (58) : enregistrements et serveurs de noms, DNSSEC,
redirections et transferts de courrier (une redirection détourne le courrier), envoi à une
liste de diffusion, filtres d'adresses IP et configuration des bases et des clusters, créations
de clusters, de groupes de nœuds et de stockage objet ; OVHcloud (52) : enregistrements,
serveurs de noms, DS et DNSSEC, import, remise à zéro et restauration d'une zone, changement de
contact, résiliation d'une zone ou d'un VPS, redémarrage, arrêt, réinstallation et retour à un
instantané d'un VPS, libération d'une adresse IP.

Points **à confirmer aux essais réels** : Scaleway — essai `iam_ssh_key_list` (demande une
permission de lecture d'IAM à la clé : une clé limitée à un produit échouerait à l'essai), forme
des corps d'erreur (`type`, `message`), débit, taille de page maximale (100 d'après la
documentation), 10 listes sans pagination décrite, webhooks des courriels transactionnels
(opérations de gestion gardées, remise par SNS non étudiée) ; Infomaniak — débit (60 appels par
minute d'après la documentation), enveloppe `{ result, data, total, pages }` et fin des listes,
code d'erreur `/error/code`, portées d'un jeton d'API, liste des adresses d'un service de
courrier à curseur dont la suite n'est pas décrite (première page seulement), paramètres
`filter` (objet `deepObject`) non repris ; OVHcloud — jeton d'un compte de service accepté en
`Bearer` par l'API v1 sur `eu.api.ovh.com` et point de jeton `www.ovh.com/auth/oauth2/token`
(pris dans la documentation publique d'OVHcloud, la description ne déclare que le parcours par
code), portée `all` et politique IAM du compte de service (sans politique, tout appel est
refusé `403`), durée du jeton, forme des corps d'erreur (`class`, `message`), débit, paramètre
`iamTags` non repris.

Services prévus au lot C7 quater **reportés** (ROADMAP, « Compléments du lot C7 quater »), avec
leur raison :

| Service | Raison du report |
| :--- | :--- |
| Gandi | Référence de l'API v5 rendue en pages HTML depuis des sources RAML non publiées ; `api.gandi.net/v5/…/openapi.json` répond `401` sans clé : aucune description lisible par machine sans compte |
| IONOS | Descriptions des API (Cloud, DNS, domaines) servies `401` sans compte depuis l'environnement ; documentation Redoc non extraite |
| Clever Cloud | Description OpenAPI publique de l'API v2, mais authentification OAuth 1.0a (signature HMAC-SHA1 de chaque requête) : moyen absent, reporté avec OAuth 1.0a (besoin `lyxal_crypto`) ; les jetons d'API récents de Clever Cloud n'ont pas été étudiés |
| Outscale | Signature propre de chaque requête (« OSC4 », dérivée de SigV4 avec d'autres préfixes) : moyen absent, à décider par le CTO |
| o2switch | Non étudié à ce lot (aucune API publique d'hébergeur connue ; non vérifié) |
| OVHcloud, compléments | Signature propre de l'API v1 (clé d'application, clé de consommateur, SHA-1 de la requête : **non écrite**, besoin `lyxal_crypto` réservé au CTO) ; OAuth 2.0 par code (parcours déclaré par les descriptions) ; API v2 (suite des listes dans l'en-tête `X-Pagination-Cursor` : style de pagination absent) ; autres API v1 (`cloud`, `dedicated`, `ip`, `hosting`, `email`, `sms`, `order`, `me` complet) ; points d'accès du Canada et des États-Unis |
| Scaleway, compléments | Instances, Elastic Metal, Apple silicon, conteneurs et fonctions Serverless, Secret Manager et Key Manager (secrets par nature), Object Storage (API S3, signature SigV4 par région), Cockpit, bases Redis, MongoDB et Serverless SQL, files de messages, hébergement web, domaines (enregistrement, commandes facturées) ; déclencheurs par interrogation proposés (`dns_zone_list`, `iam_log_list`, `transactional_email_email_list`) |
| Infomaniak, compléments | OAuth 2.0 par code (portées dans l'extension `x-scopes`, que le générateur ne lit pas) ; kDrive, kChat, kMeet, lettres d'information, billetterie, vidéo et radio, IA, URL courtes ; filtres, signatures et accès du courrier ; conversion de médias ; invitations ; sites d'un hébergement web (réponses à mot de passe : chemin Rust qui le retire) ; achat et transfert de noms de domaine |

## Décisions prises au lot C7 quater, absentes du plan (validées par le CTO le 2026-12-23 (délégation))

| Point | Décision |
| :--- | :--- |
| Périmètre du lot | Trois connecteurs livrés (Scaleway, Infomaniak, OVHcloud) sur cinq hébergeurs visés ; Gandi et IONOS n'ont aucune description lisible sans compte |
| Catégorie | Catégorie nouvelle `hosting` (libellés « Hébergement » / « Hosting ») |
| Scaleway, périmètre | 13 produits choisis parmi la cinquantaine de descriptions publiées : réseau, DNS, IAM, Kubernetes, bases gérées, stockage bloc, registre, courriels transactionnels, facturation ; Instances et Elastic Metal reportés (taille et données utilisateur), Secret Manager et Key Manager écartés (secrets par nature) |
| Scaleway, clé | Moyen `api_key_header` sur `X-Auth-Token` : seule la clé secrète est saisie ; l'identifiant de la clé (`access_key`) n'est pas demandé |
| Scaleway, essai | `iam_ssh_key_list` : seule liste sans entrée exigée commune à toutes les clés ; elle demande une permission d'IAM |
| Scaleway, données utilisateur | Lecture des données utilisateur (cloud-init) des groupes de nœuds exclue (elles peuvent porter des secrets) ; le champ d'entrée `user_data` de la création d'un groupe de nœuds (`k8s_pool_create`) est gardé (configuration écrite par l'appelant, jamais rendue) ; clés d'API d'IAM exclues en entier (suppression comprise) : identifiants gérés dans la console |
| Scaleway, adresses signées | Sauvegardes exportées et journaux d'une base exclus : leur `download_url` signée donne accès au contenu sans autre identifiant |
| Infomaniak, licence | Description non recopiée bien qu'elle déclare « MIT License » : l'adresse de licence donnée répond `404`, aucun texte à recopier avec elle |
| Infomaniak, périmètre | 8 services d'hébergement par `[scope]` (225 opérations sur 1 661) ; le reste en ROADMAP |
| Infomaniak, moyen | Jeton d'API seul ; OAuth 2.0 par code reporté (portées dans `x-scopes`) |
| Infomaniak, pagination | Pages `page` / `per_page` déclarées par `[pagination] default` ; `limit`, `skip`, `order_for` et `return` (autre découpage et options de présentation) non repris (`[inputs] query_omitted`) |
| Infomaniak, motif | Motif du nom d'un enregistrement DNS (`source`) réécrit sans anticipation (`[inputs.body_patterns]`) : étiquettes de 63 caractères au plus ; les règles IDN de la description sont laissées au service |
| Infomaniak, variantes par invitation | Création d'un projet et d'un utilisateur OpenStack gardées dans leur variante par invitation (aucun mot de passe en entrée), variantes à mot de passe exclues |
| OVHcloud, moyen | Compte de service OAuth 2.0 `client_credentials` déclaré depuis la **documentation publique** d'OVHcloud (point de jeton, portée `all`), absent des descriptions ; signature propre de l'API v1 non écrite |
| OVHcloud, périmètre | API `domain` et `vps` du point d'accès Europe, plus `GET /me` pour l'essai ; un connecteur par région écarté (étiquette d'adresse possible plus tard : le point de jeton diffère aussi par région) |
| OVHcloud, prudence | Fichiers SMD, `backupftp/password` (mot de passe envoyé au titulaire, rien ne transite), jetons de résiliation : exclus par prudence |
| Générateur, référence d'un paramètre | `resolve` : le schéma écrit à côté de la référence d'un paramètre (`{"$ref": …, "schema": {"default": 1}}`, OpenAPI 3.1) est fusionné avec celui du paramètre référencé au lieu de le remplacer (sans cela `page` et `per_page` d'Infomaniak perdaient leur type) ; un schéma qui n'est pas un objet (`"schema": []`) est ignoré ; essai unitaire ; génération des autres connecteurs identique (contrôlée par `check_connectors.py`) |
| Générateur, valeurs entre guillemets | Une liste de valeurs admises d'un texte dont **toutes** les valeurs sont écrites entre guillemets (`enum: ['"dbaas"', '"kaas"']`, quatre champs d'Infomaniak) perd ses guillemets, noté dans le rapport : le service attend le texte nu ; essai unitaire |
| Infomaniak, exemples et listes de la description | Entrées de 20 cas fixées par `[cases.input]` (nombres, booléens et listes écrits en texte dans les exemples) ; listes de valeurs qui ne sont qu'un exemple non reprises (`[inputs] open_values` : `flavor` « see link below », `pack_id`, `region`, `version`) ; téléphone d'un contact de nom de domaine contrôlé comme un texte (`[inputs] plain` : format EPP `+41.220000000`, refusé par la règle `phone` du Core) |
| Signalé, rien d'écrit | Signature SHA-1 de l'API v1 d'OVHcloud, OAuth 1.0a (Clever Cloud), signature OSC4 (Outscale) : besoins `lyxal_crypto` ou moyens nouveaux réservés au CTO ; pagination par en-tête de curseur (API v2 d'OVHcloud) ; portées lues dans `x-scopes` (Infomaniak) ; paramètres de requête `deepObject` |

## Connecteurs du lot C7 ter : téléphonie et messagerie conversationnelle

Deux connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c7_ter`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits à la
relecture ; noms, descriptions et catégorie `telephony` dans `seeds/connect_i18n.surql`. Aucune
des deux descriptions ne porte de licence ouverte : elles ne sont **pas recopiées** (empreinte
dans `coverage.md`). Chaque connecteur a une opération d'essai appelable sans entrée ; aucun n'a
de « qui suis-je ». **Aucun** moyen d'authentification ni format déclaré nouveau ; un seul
changement du générateur : un entier d'exemple hors de l'intervalle signé de 64 bits est écarté
des cas enregistrés (identifiants `uint64` de Ringover).

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `ringover` | OpenAPI 3.1.1 « Ringover Public API » 2.1.0 (`developer.ringover.com/web/openapi_public.yml`), licence propriétaire | Clé d'API posée telle quelle dans `Authorization` (moyen `bearer`, `token_template` `{token}`) ; région en étiquette d'adresse `region` de la configuration (`public-api` Europe, `public-api-us` États-Unis) | 165 dans 10 services (équipe, groupes, numéros et serveurs vocaux ; utilisateurs ; appels, rappels, étiquettes et transcriptions ; campagnes d'appels ; campagnes de parcours ; Empower ; contacts et numéros bloqués ; conversations et SMS ; WhatsApp ; réunions) ; 36 exclues | Listes par décalage (10, dont 9 par `limit_offset` / `limit_count`), par curseur (4) ; 6 `POST` qui ne font que lire (recherche d'appels, appels en cours, tâches, journaux et appels d'Empower, conversations WhatsApp) ; erreurs lues dans le statut HTTP ; débit déclaré de 2 appels par seconde |
| `iadvize` | Schéma GraphQL (SDL) d'iAdvize, lu dans le script de sa documentation statique (`graphql.iadvize.dev`), sans licence ; chaîne G2 | Moyen `session` : adresse électronique et mot de passe d'un utilisateur échangés au point `oauth2/token` (formulaire `grant_type=password`) contre un jeton de 12 heures, les deux valeurs rangées dans `lyxal_secrets` | 55 dans 6 services (projets, connecteurs et indicateurs ; conversations closes, étiquettes, conversions et visiteurs ; utilisateurs, groupes, rôles et compétences ; distribution et campagnes d'engagement ; bases de connaissances ; messages sortants SMS et WhatsApp) ; 23 exclues | 31 requêtes et 24 mutations, toutes en `POST /graphql` ; 14 listes par curseur `pageInfo` (`graphql_cursor`), nœuds des arêtes sélectionnés (`edge_nodes`), connexions imbriquées non sélectionnées ; erreurs `graphql_errors` |

Opérations **exclues parce qu'un secret y passerait** (entrées et réponses décrites cherchées sur
`password`, `secret`, `token`, `key`, `totp`, `pin`) : Ringover — les 7 opérations des webhooks
(les réponses portent les clés de signature `signing_key` et `event_signing_keys` ; la
suppression part avec elles : cycle de vie à tenir en Rust), `POST /mcp/{token}` (clé d'API dans
le chemin), code d'accès d'une salle de conférence (`pincode` dans le chemin), création et listes
des réunions (code `pin` rendu) ; iAdvize — création et modification d'un utilisateur
(`password` en entrée : `userCreate`, `userUpdate`, `professionalCreate`, `professionalUpdate`),
authentification d'un visiteur d'essai (identifiants en entrée, `accessToken` rendu), réglage de
la messagerie authentifiée d'un projet (`publicKey`, exclu par prudence ; le champ n'est jamais
sélectionné par les lectures d'un projet, `[graphql] omit_fields`). Les champs nommés `key` qui
restent (données personnalisées d'iAdvize) sont des noms de paires clé / valeur, pas des secrets.

Autres exclusions : Ringover — provisionnement SCIM 2.0 (17 opérations destinées à un
fournisseur d'identité), point MCP, envoi `multipart/form-data` d'un appel à Empower et import
CSV de prospects (automatiques), téléchargement d'un fichier du CDN, statistiques d'Empower à
sortie JSON ou CSV, `POST /contacts` (corps à deux formes : filtre ou création), `POST /users`
(dépréciée, remplacée par l'invitation, reprise) ; iAdvize — 4 requêtes dépréciées
(automatiques), 8 mutations dont les refus sont rendus dans `userErrors` d'une réponse `200`
(liste d'une union, que le format déclaré ne lit pas : un refus sortirait comme un succès vide),
2 anonymisations dont l'issue est rendue par `succeeded` à côté de l'objet, 3 requêtes que le
document généré ne sait pas sélectionner (`metrics`, `visitorConversationCustomData`,
`satisfactionSurveyResponses`).

Écritures marquées sensibles en plus des suppressions : Ringover — rappels et appels lancés,
actions sur un appel en cours (tonalités, raccrochage, transfert), démarrage et remise à zéro
d'une campagne, envoi de SMS et de messages WhatsApp, attribution d'un numéro ; iAdvize — envoi
de SMS et de messages WhatsApp sortants.

Points **à confirmer aux essais réels** : Ringover — clé acceptée sans préfixe dans
`Authorization` (la référence l'écrit ainsi), hôte de la région des États-Unis, fin des listes
par décalage (page vide ou plus courte que `limit_count`), plafond `limit_offset` des appels
(9 000), débit (2 par seconde déclarés), forme des corps d'erreur, grandeur réelle des
identifiants `uint64` rendus (`call_id`, `channel_id` : arrondis par la base au-delà de
2^63 − 1) ; iAdvize — demande de jeton
(`grant_type=password`, champ `expires_in` rendu, limite de 10 connexions par minute et par
utilisateur), absence de point de déconnexion, taille de page par défaut et plafond de `first`
(100 d'après la documentation), forme de `errors[].extensions.code`, débit (non publié),
sélections générées (profondeur 2) acceptées par le serveur.

Services prévus au lot C7 ter **reportés** (ROADMAP, « Compléments du lot C7 ter »), avec leur
raison :

| Service | Raison du report |
| :--- | :--- |
| Didomi | Description OpenAPI 3.0.2 publique (`api.didomi.io/docs`, sans licence) et moyen `session` suffisant (`POST /v1/sessions`, clé d'API contre un jeton d'une heure), mais description trop inexacte pour générer : listes décrites en tableaux quand le service rend `{ total, limit, skip, data }`, `$limit` et `$skip` absents de la plupart des listes, schémas référencés manquants, paramètre de chemin non déclaré ; à reprendre avec des corrections écrites à la main |
| Docage | Description OpenAPI 3.1.1 publique (`api.docage.com/openapi/v2-fr.json`, sans licence, Basic adresse électronique et clé) : toutes les listes sont des `GET` à corps de requête (que le transport déclaré n'envoie pas) et le dépôt des documents d'un parcours de signature est en `multipart/form-data` de fichiers : formats manquants, connecteur réduit à des lectures unitaires sans intérêt |
| Diabolocom | Collection Postman seulement, aucune description OpenAPI publique |
| Sarbacane | Référence en pages HTML (`developers.sarbacane.com`), aucune description lisible par machine |
| Societe.com | Référence en une page HTML (`api.societe.com`), aucune description lisible par machine |
| Pappers | Documentation refusée depuis l'environnement (`403`) ; aucune description servie sans clé trouvée |
| Plezi | Portail des développeurs injoignable le 2026-12-23 ; description de l'application en erreur (`500`) |
| Kaspr, Axeptio, Oodrive Sign, Contralia | Aucune description publique trouvée (hôtes de documentation injoignables, `404` ou `401`) |
| Ringover, compléments | Webhooks (18 événements décrits : abonnement à tenir en Rust, clés de signature rendues à la création) ; création d'un contact (`POST /contacts`, à écrire à la main) ; envoi d'un enregistrement à Empower (multipart) ; import CSV de prospects ; SCIM |
| iAdvize, compléments | Mutations à `userErrors` et anonymisations (style d'erreur lisant une liste de refus dans un `200`, ou fonctions propres) ; création d'utilisateurs (mot de passe en entrée : chemin Rust) ; indicateurs `metrics` et réponses aux enquêtes ; webhooks et API REST historique |

## Décisions prises au lot C7 ter, absentes du plan (validées par le CTO le 2026-12-23 (délégation))

| Point | Décision |
| :--- | :--- |
| Périmètre du lot | Deux connecteurs livrés sur quinze services visés (trois à cinq étaient attendus) : Didomi et Docage ont une description publique mais ne donnent pas un connecteur honnête avec les formats existants ; les onze autres n'ont aucune description publique lisible par machine |
| Garde du rattachement | L'événement de table `connect_connection_app_guard` **écrit** `connect_app.guarded_at` (champ nouveau) à chaque rattachement d'une connexion : seule façon trouvée, sur SurrealDB 3.3.4, de faire entrer en conflit la création d'une connexion et la fermeture de son application ; l'écriture passe par un événement parce que l'auteur d'une connexion n'a pas `connect.app.manage` |
| Fermeture avant destruction | `fn::connect_app_close` (interne) désactive l'application dans les deux fonctions de destruction ; une destruction en échec laisse l'application désactivée (rouverte par `fn::connect_app_update`) plutôt que de la rouvrir d'elle-même |
| Journal de l'application | `connect_app_event` ignore une écriture de garde seule (`guarded_at` changé sans changement d'état) : ni ligne de journal ni événement `connect.app.*` à chaque connexion créée |
| Parcours OAuth | `fn::connect_oauth_consume` et `fn::connect_oauth_complete` refusent `CONNECT_APP_DISABLED` (code existant) quand l'application n'est plus active ; auparavant une application désactivée après le début d'un parcours le laissait conclure |
| Catégorie | Catégorie nouvelle `telephony` (Ringover), libellés français et anglais ; iAdvize rangé dans `marketing` et `communication` |
| Ringover, région | Étiquette d'adresse `region` de source `config` (liste fermée `public-api`, `public-api-us`) plutôt que deux connecteurs : une clé d'API ne vaut que pour sa région |
| Ringover, clé | Moyen `bearer` avec `token_template` `{token}` : la clé est posée seule dans `Authorization`, sans le mot `Bearer` |
| Ringover, cas enregistrés | Adresses électroniques, noms et numéros en texte des exemples remplacés (`[cases.replace]` : `@exemple.test`, tranches de numéros fictifs de l'Arcep) ; les numéros d'exemple **entiers** du fournisseur (numéros de démonstration de la description, que `[cases.replace]` ne remplace pas) et quelques prénoms et noms génériques d'exemple restent |
| Générateur, entiers d'exemple | Un entier d'exemple hors de l'intervalle signé de 64 bits (exemple `uint64` d'un identifiant de Ringover) est écarté des cas enregistrés, la valeur minimale du schéma prise à la place : SurrealDB le lit comme un flottant arrondi et le cas ne se rejouait pas à l'identique ; essai unitaire ; génération des autres connecteurs identique (contrôlée par `check_connectors.py`) |
| Identifiants `uint64` | Signalé, rien d'écrit : un identifiant au-delà de 2^63 − 1 rendu en nombre JSON serait arrondi par la base dans la sortie d'une opération (limite du format, pas propre à Ringover) ; les entrées d'identifiant d'appel et de canal de Ringover sont des textes ; à confirmer aux essais réels, puis à porter au CTO s'il se produit |
| Ringover, webhooks | Aucun déclencheur : créer un webhook rend sa clé de signature ; les 7 opérations des webhooks sont exclues (suppression comprise) jusqu'à l'abonnement tenu en Rust |
| iAdvize, source | Le schéma n'est pas servi seul : le texte SDL est extrait, hors dépôt, du script de la documentation statique publique (`graphql.iadvize.dev`) ; sans licence, non recopié, pas de `[source] download` (`spec_watch.py` le dit indisponible) |
| iAdvize, moyen | Moyen `session` existant pour un échange OAuth 2.0 par mot de passe (`grant_type=password`) : adresse électronique et mot de passe d'un utilisateur d'iAdvize rangés dans `lyxal_secrets`, jeton de 12 heures gardé en mémoire par nœud ; aucun moyen nouveau |
| iAdvize, refus dans un succès | Les mutations qui rendent leurs refus dans `userErrors` (liste d'une union) sont exclues plutôt que livrées : le style `graphql_errors` lit `errors` et le membre rendu d'une union (`errors.rejection`), pas une liste de refus à côté d'un objet nul |
| iAdvize, clé publique | `AuthenticatedMessagingSettings.publicKey` jamais sélectionné et sa mutation exclue : ce n'est pas un secret au sens strict, mais un réglage d'authentification nommé « key » |
| iAdvize, scalaires | `LegacyId` contrôlé comme un entier, `Duration` comme un texte (`[graphql.scalars]`) |

## Connecteurs du lot C7 bis : commerce et logistique

Trois connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c7_bis`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits à la relecture
(glossaire, section `[expedition]`) ; noms, descriptions, catégories `logistics` et `events` et
déclencheur dans `seeds/connect_i18n.surql`. Les descriptions de Sendcloud et de Weezevent sont
sous licence Apache 2.0 et recopiées sans modification avec le texte de la licence
(`specs/sendcloud/`, `specs/weezevent/`) ; celle de Boxtal ne porte pas de licence et n'est pas
recopiée (empreinte dans `coverage.md`). Chaque connecteur a une opération d'essai appelable
sans entrée ; aucun n'a de « qui suis-je ». Aucun moyen d'authentification ni format déclaré
nouveau ; trois changements du générateur : en-tête `Authorization: Basic` attendu dans les cas
d'un moyen `basic` (que le banc de rejeu ouvre avec un identifiant et un mot de passe fictifs),
types déclarés ensemble (`type: [string, object]`) admis tels quels quand l'un est un scalaire,
et réglage `[inputs] merge_alternatives`.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `sendcloud` | 32 des 34 descriptions OpenAPI 3.1 de l'API v3 de Sendcloud (`sendcloud.dev/.openapi/v3/<domaine>/openapi.yaml`, Apache 2.0), réunies | Connexion d'application OAuth 2.0 `client_credentials` (`account.sendcloud.com/oauth2/token`, clés de l'intégration en Basic, portée `api`, jeton d'une heure), ou clé publique et clé secrète en Basic à chaque appel | 119 dans 16 services (expéditions et étiquettes, colis, options et tarifs, commandes, intégrations, retours, enlèvements, points relais, adresses, contrats, réglages d'expédition, factures, délais et rapports, assistance, abonnements aux événements, compte) ; 11 exclues | Listes à curseur lues dans l'en-tête `Link` (14 listes) ; 7 `POST` qui ne font que lire (options et tarifs, droits et taxes, validation d'une adresse ou d'un retour, disponibilité d'un point relais) ; documents d'un colis rendus en binaire (PDF) ; déclencheur `events` (webhook saisi, HMAC-SHA256 hexadécimal du corps dans `Sendcloud-Signature`, secret saisi) ; débit de 1 appel par seconde |
| `boxtal` | OpenAPI 3.0.1 « API v3 » (3.1.0) de Boxtal, lue dans la réponse que charge la page de documentation (`developer.boxtal.com`), sans licence | Clé d'accès et clé secrète de l'application « API v3 » en Basic | 8 dans 2 services (points de proximité ; commandes d'expédition, suivi, documents, catégories de contenu) ; 7 exclues | Erreurs lues dans `errors[0].code` ; souscriptions aux webhooks exclues (clé de validation en entrée et en sortie) |
| `weezevent` | OpenAPI 3.1 de WeezTicket v1, WeezAccess v1 et WeezPay v2 (`docapi.weezevent.com`, Apache 2.0), réunies sous l'hôte commun (chemins `/ticket`, `/access`, `/pay/v2`) | Connexion d'application OAuth 2.0 `client_credentials` (`accounts.weezevent.com`, identifiants du client dans le corps, aucune portée, jeton de 5 minutes) | 122 dans 6 services (billetterie ; contrôle d'accès ; événements, lieux et monnaies de WeezPay ; produits, prix et moyens de paiement ; porte-monnaie et rechargements ; transactions et transferts), dont l'essai `service_check` écrit à la main ; 8 exclues (3 points de jeton ; 5 qui reçoivent ou rendent un secret : mot de passe d'un utilisateur de WeezPay, secret TOTP d'un billet) | `organization_id` en entrée de chaque opération ; listes de WeezPay par l'en-tête `Link` (11), codes promotionnels par `limit` et `offset` ; `PUT` nommés `…_replace`, `PATCH` nommés `…_update` |

Écritures marquées sensibles en plus des suppressions : Sendcloud — annonce d'une expédition au
transporteur (étiquette payante, 4 variantes), étiquettes d'une commande, annulations d'une
expédition, d'un retour et d'un enlèvement, création d'un retour et d'un enlèvement, clôture
d'un ordre Deutsche Post (21 écritures sensibles) ; Boxtal — commande d'une expédition et son
annulation ; Weezevent — toutes les écritures de WeezPay (paiement sans espèces : rechargements,
transferts, actions sur les transactions et les porte-monnaie), échange d'un billet de revente,
passage enregistré au contrôle d'accès, codes promotionnels par lot (65 écritures sensibles).

Points **à confirmer aux essais réels** : Sendcloud — jeton demandé avec la seule portée `api`
(les portées fines de la description sont offertes, aucune n'est exigée), en-tête `Link` de
chaque liste, réponse de l'API à l'en-tête `Accept` par défaut pour les documents d'un colis,
secret du webhook (clé de signature de l'intégration, sinon clé secrète de l'API), débit ;
Boxtal — forme des documents d'expédition, codes d'erreur, débit (non publié) ; Weezevent —
réponse de l'essai (liste vide attendue pour une tâche inconnue), en-tête `Link` des listes de
WeezPay, listes de WeezTicket rendues entières, débit (non publié), droits du client par
produit.

Services prévus au lot C7 bis **reportés** (ROADMAP, « Compléments du lot C7 bis »), avec leur
raison :

| Service | Raison du report |
| :--- | :--- |
| Mirakl | Descriptions OpenAPI servies derrière l'authentification du portail (`401`) ; adresse propre à chaque opérateur (adresse libre) |
| Mondial Relay, Chronopost | Webservices SOAP / XML : hors des formats du paquet |
| Hiboutik | Description JSON servie dans chaque compte seulement ; adresse `{compte}.hiboutik.com` |
| Cdiscount | Référence d'Octopia en pages, aucune description lisible par machine trouvée |
| Lightspeed | Retail X-Series et Restaurant K-Series livrés au lot P10 ; Retail R-Series et eCom : autres API, à étudier un par un |
| WiziShop, Zelty, Zenchef | Documentation non joignable sans compte (`403`, `404` ou `502` le 2026-12-23) |
| leboncoin (pro) | API réservée aux partenaires |
| Sendcloud, compléments | Envois `multipart/form-data` (2) ; contrats transporteurs et connexions de remise créés ou modifiés (secret en entrée) ; documents en ZPL ou PNG ; « qui suis-je » ; déclencheurs par interrogation |
| Boxtal, webhooks | Souscriptions à tenir en Rust (clé de validation) ; signature `x-bxt-signature` (HMAC-SHA256 du corps, encodage non documenté) : déclencheur à écrire après un essai réel |
| Weezevent, webhooks | Créés par Weezevent à la demande ; signature PBKDF2-HMAC-SHA256 (`SIGNATURE_256`) qu'aucune vérification existante ne couvre : besoin cryptographique signalé au CTO, rien d'écrit |

## Décisions prises au lot C7 bis, absentes du plan (validées par le CTO le 2026-12-23 (délégation))

| Point | Décision |
| :--- | :--- |
| Périmètre du lot | Trois connecteurs livrés sur quinze services visés : les autres sont reportés avec leur raison plutôt que décrits de mémoire ou livrés à moitié ; Ankorstore est livré au lot C7 septies |
| Catégories | Deux catégories nouvelles, `logistics` (Sendcloud, Boxtal) et `events` (Weezevent), avec leurs libellés français et anglais (`seeds/connect_i18n.surql`) : aucune catégorie existante ne les désignait |
| Générateur, moyen `basic` | Les cas d'un moyen `basic` attendent `Authorization: Basic` (identifiant et mot de passe fictifs `identifiant-essai` et `mot-de-passe-essai`) et le banc de rejeu ouvre la connexion avec eux (`tests/it/execute.rs`) : aucun connecteur généré n'avait encore ce moyen pour ses cas ; essai unitaire ajouté ; ni le format de paquet ni le code d'exécution ne changent |
| Générateur, types déclarés ensemble | Un schéma `type: [string, object]` (OpenAPI 3.1) dont un type est un scalaire est contrôlé par `allowed_types` sur les types déclarés ; il était ramené à « la forme la plus large », bornée par sa taille sérialisée, ce qui refusait le scalaire (corps d'une réponse journalisée de Sendcloud : texte ou objet) ; un `null` écrit sans guillemets dans la liste (`["string", null]`, Weezevent) est lu comme `"null"` ; objet ou liste seuls : inchangé ; essai unitaire ; génération des autres connecteurs identique (contrôlée par `check_connectors.py`) |
| Générateur, formes au choix | `[inputs] merge_alternatives` (`true`) : une partie d'un `allOf` qui n'est qu'un `oneOf` / `anyOf` d'objets décrits apporte les propriétés de toutes ses formes, aucune exigée (Sendcloud : commande désignée par `order_id` ou par `order_number` ; sans le réglage, ces propriétés étaient perdues et refusées comme inconnues) ; sans le réglage, génération inchangée ; essai unitaire |
| Cas contraires au schéma | Sendcloud : montants en texte pour un nombre (`duties_and_taxes_calculate`), textes vides dans des champs facultatifs (3 cas) ; Weezevent : textes vides (`ticket_event_create`) : entrées des cas fixées (`[cases.input]`), le schéma fait foi ; un texte vide reste refusé (le champ s'omet ou se met à `null`) |
| Weezevent, valeurs sans type | `[inputs] untyped_values` : la description laisse sans type 24 valeurs (corps en `oneOf`, `max_choices` décrit par son seul minimum, type « int » inconnu) : tout type JSON admis, noté dans le rapport |
| Weezevent, secrets | Cinq opérations exclues parce qu'un secret y passerait par une opération déclarée, donc par la base : création, lecture, liste et modification d'un utilisateur de WeezPay (mot de passe en entrée de la création et dans la réponse décrite des quatre), lecture d'un participant par le code-barres de son billet (`totp_secret` dans la réponse) ; elles reviendront avec un chemin Rust qui retire le secret avant la fonction de réponse |
| Boxtal, source | La description n'est pas servie seule : elle est lue dans la réponse JSON que la page publique de documentation charge sans compte (`private-gateway.boxtal.com/cms/open-api-specification?slug=api-v3`, membre de données extrait hors dépôt) ; sans licence, non recopiée, pas de `[source] download` (`spec_watch.py` la dit indisponible) |
| Boxtal, moyen et serveur | Basic seul (le jeton temporaire de `POST /iam/account-app/token` donne les mêmes droits) ; serveur de production seul (`api.boxtal.com`) : le serveur de test est sur un autre domaine (`api.boxtal.build`), qu'une étiquette d'adresse ne joint pas |
| Boxtal, souscriptions | Les quatre opérations des souscriptions aux webhooks sont exclues : la clé de validation (`webhookSecret`) est une entrée exigée et un champ rendu |
| Sendcloud, portées | Aucune portée fine exigée par opération (`[scopes]` vides) : la documentation demande le jeton avec la portée `api`, qui donne toutes les portées accordées à l'intégration ; les portées fines restent offertes à la création d'une connexion (`offered_scopes`) ; le refus vient de Sendcloud (`403`) |
| Sendcloud, secrets en entrée | Création et modification d'un contrat transporteur (`contract_data` : identifiants du compte chez le transporteur) et d'une connexion de remise des événements (`auth_config`) exclues ; lecture, liste et suppression gardées ; début d'autorisation OAuth d'un service tiers (Klaviyo) exclu |
| Sendcloud, liste des retours | Les adresses `next` et `previous` rendues dans le corps (en `http://` dans l'exemple) ne sont pas suivies : `cursor` et `page_size` restent des entrées, le corps entier est rendu |
| Sendcloud, documents | `[output] binary` : PDF rendu `{ size, content_type, content_base64 }` ; le choix du format par l'en-tête `Accept` (ZPL, PNG) n'est pas repris (en-tête réservé du générateur) |
| Sendcloud, déclencheur | `events` en `webhook_manual`, vérification `hmac` (HMAC-SHA256 hexadécimal du corps brut, en-tête `Sendcloud-Signature`), secret saisi (`supplied`) : la clé de signature se règle dans l'intégration chez Sendcloud ; type lu dans `/action` ; les abonnements de l'API « event subscriptions » ne sont pas tenus en Rust |
| Sendcloud, noms | Table `[names]` relue dès la première génération (`shipment_announce`, `order_label_create_sync`, `shipping_option_list`, `support_ticket_…`, statuts au singulier) ; stables à partir de `0.1.0` |
| Sendcloud et Boxtal, téléphones | Texte libre (`[inputs] plain`) : la règle `phone` du Core (E.164) déduite du nom n'est pas posée, aucune des deux descriptions n'impose de format |
| Sendcloud, débit | `per_second = 1` (100 écritures par minute, le plus bas des deux débits documentés) |
| Weezevent, essai | Toute opération générée exige l'identifiant d'une organisation ou d'une tâche : l'essai `service_check` est écrit à la main (gardé par `keep`), il demande l'état d'une tâche de fond d'identifiant fixe et inconnu (`GET /ticket/async-tasks/actions`), sans organisation ni droit sur un produit ; réponse attendue (liste vide) à confirmer aux essais réels |
| Weezevent, organisation | `organization_id` reste une entrée de chaque opération, comme le déclare la description, et non un réglage de la connexion |
| Weezevent, noms et libellés | Noms préfixés par l'API (`ticket_`, `access_`, `pay_`), sans le segment `organizations` ; `PUT` en `…_replace`, `PATCH` en `…_update` ; libellés français suffixés du nom du produit |
| Weezevent, sorties | Trois listes que la description décrit comme un seul objet (prix, catégories de produits, options de moyen de paiement) rendent le corps entier (aucun pointeur deviné) |
| Weezevent, périmètre | Webservice d'import de billets (sans schéma de sécurité), WeezCrew (GraphQL, autre hôte et autre clé) et API historique v3 non repris ; les trois opérations de jeton de la description sont exclues (point de jeton du moyen) |
| Exemples | Adresses de courriel ramenées à `@exemple.test`, numéros de téléphone, adresse postale et dates de naissance remplacés (`[cases.replace]`) ; noms d'exemple des descriptions gardés (personnages fictifs) |

## Connecteurs du lot C7 : BTP, ERP et comptabilité

Deux connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c7`, groupe propre) ; données et opérations déclarées
jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits à la relecture
(glossaire, section `[chantier]`) ; noms et descriptions dans `seeds/connect_i18n.surql`. Les
deux descriptions ne portent pas de licence et ne sont pas recopiées (`[source] download` et
empreinte dans `coverage.md`). Chaque connecteur a une opération d'essai appelable sans entrée ;
aucun n'a de « qui suis-je ». Aucun moyen d'authentification ni format déclaré nouveau ; deux
réglages du générateur nouveaux (`tag` d'une règle `[[scope.rules]]`, `[inputs] open_values`).

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `procore` | OpenAPI 3.0.0 complète de l'API REST de Procore (`developers.procore.com/api/v1/resource_groups/full_oas?version=1`, 68 Mio, 3 463 opérations, 687 étiquettes) | OAuth 2.0 par code (`login.procore.com/oauth/authorize`, `/oauth/token`, `/oauth/revoke` ; identifiants du client dans le corps, sans PKCE, jeton d'environ 1 h 30 et jeton de renouvellement), ou compte de service en connexion d'application `client_credentials` au même point de jeton | 575 dans 14 services (compte, entreprise et référentiels, projets, annuaire de l'entreprise, annuaire du projet, documents, demandes d'information (RFI), plans, observations, liste de réserves, journal de chantier, photos, tâches, budget) ; 2 889 exclues : 2 775 hors du périmètre, 4 points OAuth, 60 versions antérieures d'une opération retenue, 37 dépréciées, 8 envois `multipart/form-data`, 3 téléchargements rendus par une redirection, 1 corps sur `GET` | Catégorie nouvelle `construction` ; périmètre `[scope]` par étiquettes ; entreprise de l'appel en entrée `procore_company_id`, posée dans l'en-tête `Procore-Company-Id` (exigée par 573 opérations) ; version dans le chemin de chaque opération ; 154 listes par l'en-tête `Link`, 6 par numéro de page ; filtres `filters[created_at]`, `[updated_at]` et `[log_date]` en intervalle « début...fin » (`[inputs] plain`) ; modèle d'import du budget rendu en binaire ; essai et « qui suis-je » `user_whoami` ; erreurs par code HTTP |
| `inqom` | OpenAPI 3.0.4 « Fred Api » inscrite dans la page de documentation d'Inqom (`api.inqom.com/api/documentation`, 886 opérations) | OAuth 2.0 par code (`auth.inqom.com/identity/connect/authorize` et `/token`, identifiants du client dans le corps, sans PKCE ; portées `openid email offline_access apidata accountingdocumentsapi` ; jeton de renouvellement) | 70 dans 7 services (comptes, journaux, exercices et balances ; écritures, lignes d'écriture et lettrages ; pièces comptables ; cabinets et entreprises ; dossiers comptables et dossier permanent ; utilisateurs et affectations ; référentiels) ; 817 exclues : 800 de l'API interne de l'application web, 14 dépréciées, 2 envois `multipart/form-data`, 1 fichier binaire déclaré en JSON | Catégorie `accounting` ; périmètre `[scope]` : chemins `/v1` et `/provisioning` ; portée `apidata` exigée par opération ; pages des lignes d'écriture demandées par l'appelant (`page_number`, 1 000 lignes par page ; nombre de pages par `dossier_entry_line_count_get`) ; recherche des dossiers d'un cabinet par numéro de page (`page`, `size`) ; `GET` qui écrivent et `POST` qui lit (`[effects]`) ; dates des filtres en « yyyy-MM-dd » (`[inputs] plain`) ; libellés anglais relus (`[labels_en]`) ; « qui suis-je » `user_whoami` ; erreurs par code HTTP |

Écritures marquées sensibles en plus des suppressions : Procore — écritures par lot
(synchronisations, modifications et retraits groupés, désactivations), envois groupés de
courriels et invitation, mise à la corbeille d'une demande d'information, verrou du budget, état
d'une période financière (95 écritures sensibles) ; Inqom — écritures comptables par lot,
archivage et suppression d'un dossier archivé, déplacements de dossiers entre cabinets, retraits
d'utilisateurs, changement du type de comptabilité (14 écritures sensibles).

Points **à confirmer aux essais réels** : Procore — débit (non lu : la documentation est une
application JavaScript ; réglé prudemment à 1 appel par seconde), acceptation de PKCE, durée et
rotation du jeton de renouvellement, corps des erreurs (lus par code HTTP seulement), forme des
filtres de date en intervalle, en-tête `Link` des 154 listes et fin des 6 listes par numéro de
page, comportement des opérations sans en-tête `Procore-Company-Id` dans une zone hors des
États-Unis ; Inqom — acceptation des demandes de jeton en formulaire avec les identifiants dans
le corps, portées accordées à un client, durée du jeton (la documentation montre `expires_in` de
360 jours), débit (non publié), forme des dates (`yyyy-MM-dd` selon la description des
paramètres, `date-time` selon leur schéma), réponses des `GET` qui écrivent, casse des champs.
Les points de jeton de Procore et d'Inqom lisent un formulaire (vérifié sans identifiant au lot F5).

Services prévus au lot C7 **reportés** (ROADMAP, « Compléments du lot C7 »), avec leur raison :

| Service | Raison du report |
| :--- | :--- |
| Procore, reste de l'API | 2 775 opérations hors du périmètre (engagements et marchés, factures, ordres de modification, soumissions, inspections, incidents, plannings, matériel, estimation, appels d'offres, maquettes, flux de validation, webhooks) ; envois de fichiers en `multipart/form-data` |
| Inqom, autres API | Facturation (161 opérations, corps OData), paiement (82) et analytique (80) : descriptions propres, autres chemins de base et autres portées (`billingapi`, `paymentapi`, `analyticsapi`) ; dépôt d'une pièce comptable (`multipart/form-data`) |
| Fieldwire | Description lisible (634 blocs OpenAPI de la référence) et moyen `session` existant, mais la suite des listes est rendue dans des **en-têtes de réponse** (`X-Has-More`, `X-Last-Synced-At`) qu'aucun style de pagination ne lit (144 listes) : format de paquet à étendre d'abord (lot de format) ; 123 étiquettes à regrouper sous 64 services |
| PlanRadar | Description servie dans l'application seulement (`401` sans compte) |
| Finalcad | Documentation Postman, sans OpenAPI ; offre Entreprise |
| Archireport | Service joignable (`api.archireport.com`, version 6.40.0), toute documentation derrière un jeton (`401`) |
| Divalto | Aucun portail de développeur public joignable ; API sur partenariat |
| Cegid, EBP, EBP Bâtiment, Sage | Portails partenaires sur inscription (descriptions non publiques) |

## Décisions prises au lot C7, absentes du plan (validées par le CTO le 2026-12-23 (délégation))

| Point | Décision |
| :--- | :--- |
| Périmètre du lot | Deux connecteurs livrés sur quinze services visés : les autres sont reportés avec leur raison plutôt que décrits de mémoire ou livrés à moitié |
| Procore, périmètre | 574 opérations du cœur d'un chantier sur 3 463 (limite d'un paquet : 3 000) ; règles `[[scope.rules]]` par étiquettes de la description (`Core/…`, `Project Management/RFI/…`, `Construction Financials/Budget/…`) ; le reste est une suite du connecteur (ROADMAP), dans le même paquet tant qu'il tient sous 3 000 opérations et 64 services |
| Générateur, valeurs ouvertes | `[inputs] open_values` (noms de propriétés dont la liste de valeurs déclarée n'est pas reprise, type seul contrôlé, noté dans le rapport) : Procore déclare pour une unité de mesure (`uom`, `unit_of_measure`) une « liste » d'une phrase qui renvoie au référentiel de l'entreprise ; sans le réglage, toute unité réelle serait refusée. Aucun changement pour les autres connecteurs |
| Générateur, règle par étiquette | `tag` d'une règle `[[scope.rules]]` (expression régulière sur toute une étiquette de l'opération ; avec `path`, les deux exigés) : les chemins de Procore ne disent pas le domaine (`/rest/v2.0/companies/{company_id}/projects/{project_id}/…` est commun à une quarantaine de groupes). Aucun changement pour les autres connecteurs (`--check` rejoué) |
| Procore, versions | Une opération publiée sous plusieurs versions (`v1.0`, `v1.1`…) n'est gardée que dans sa version la plus récente non dépréciée ; les 60 précédentes sont exclues une à une (`[exclude]`) ; la version reste dans le chemin de chaque opération (adresse de base `https://api.procore.com/rest`) |
| Procore, entreprise de l'appel | L'en-tête `Procore-Company-Id` est une entrée exigée de chaque opération (`procore_company_id`), comme le déclare la description, et non un réglage de la connexion : un compte Procore accède à plusieurs entreprises |
| Procore, moyens | OAuth 2.0 par code et compte de service (`client_credentials`), écrits à la main d'après les opérations `/oauth/*` de la description (la documentation d'authentification, application JavaScript, n'a pas pu être lue) ; PKCE non déclaré ; points OAuth exclus des opérations |
| Procore, téléchargements | Trois lectures qui répondent `302` vers une adresse signée sont exclues (aucune redirection n'est suivie) ; le modèle d'import du budget, rendu dans la réponse, est gardé en binaire (`[output] binary`) |
| Procore, envois de fichiers | Les 8 opérations `multipart/form-data` du périmètre sont exclues : fichiers, versions de fichiers, dépôts de plans, pièces jointes des réserves, import de saisies directes ; les fiches se lisent, se modifient et se suppriment ; le champ `attachments` de la question d'une demande d'information, déclaré binaire, n'est pas utilisable dans un corps JSON |
| Procore, entrées | Téléphones en saisie libre (`phone`, `business_phone`, `mobile_phone` : la règle `phone` du Core exige E.164, que Procore n'impose pas) : texte (`[inputs] plain`) ; filtres et regroupements en tableaux d'objets des lignes du budget et des prévisions écartés des entrées (`[inputs] query_omitted` : aucune forme de requête déclarée ne les écrit) ; paramètres `deepObject` non repris par le générateur (champs personnalisés des filtres) ; liste des détails du budget demandée par `POST` déclarée en lecture (`[effects]`) |
| Procore, cas | Exemples de la description contraires à leur schéma (montant en texte pour un nombre ; code postal, numéro, quantité en nombre pour un texte) : entrées de 20 cas fixées au type déclaré (`[cases.input]`), le schéma fait foi |
| Procore, débit | `per_second = 1`, `burst = 10`, niveau `app` : valeur prudente, la page de documentation du débit n'ayant pas pu être lue |
| Procore, noms | Table `[names]` relue dès la première génération : créations en `…_create`, `project_rfi_…` et `external_rfi_…` au singulier, noms tronqués réécrits ; stables à partir de `0.1.0` |
| Procore, exemples | Adresses de courriel des exemples ramenées à `@exemple.test`, adresse postale et numéro de téléphone remplacés, clés et signatures des adresses signées d'exemple remplacées (`[cases.replace]`) ; noms d'exemple de la description gardés (personnages fictifs) |
| Inqom, périmètre | Chemins `/v1` et `/provisioning` seulement : la description réunit aussi l'API interne de l'application web (`/api/app` et chemins voisins, 800 opérations), sans engagement de stabilité, exclue |
| Inqom, moyen | OAuth 2.0 par code seul ; le parcours « mot de passe du titulaire » de la documentation n'est pas offert (aucun moyen ne remet un mot de passe d'utilisateur à un point de jeton, et il ne doit pas y en avoir) |
| Inqom, entrées | Téléphones et pays en saisie libre (`Phone`, `Telephone`, `Country`, sans format déclaré) : texte (`[inputs] plain`), la règle `phone` (E.164) et le code de pays ISO déduits des noms ne sont pas posés ; SIREN contrôlé (`siren`) |
| Inqom, effets | `GET …/unarchive` et `GET …/delete-archived-folder` écrivent : effet `write` imposé (jamais repris comme des lectures), la suppression est sensible ; `POST …/anouveaux/virtual` ne fait que calculer : effet `read` |
| Inqom, pages | Aucun style ne s'applique aux lignes d'écriture (pas de taille de page en entrée, fin lue dans une autre opération) : `page_number` reste une entrée, exigée par Inqom ; seule la recherche des dossiers d'un cabinet est paginée par le transport (style `page_number`) |
| Inqom, fichier du gabarit d'import | Exclu : contenu binaire déclaré en `application/json`, forme à confirmer |
| Fieldwire | Reporté plutôt que d'ajouter à ce lot un style de pagination lisant un en-tête de réponse (changement du format de paquet : contrôle Rust, SurrealQL, générateur) ; proposé comme lot de format |
| Catégories | Catégorie nouvelle `construction` (« BTP et gestion de chantier »), libellée dans `seeds/connect_i18n.surql` ; `accounting` pour Inqom |
| Glossaire | Section `[chantier]` ajoutée à `scripts/connect/glossaire.toml` |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification, format déclaré, table, fonction publique ni code d'erreur nouveau |

## Connecteurs du lot C6 bis : banque (Swan)

Un connecteur **généré** par `scripts/connect/generate.py` (chaîne GraphQL de la PR G2) depuis
le schéma public de l'API « Partner » de Swan, lu sans compte, relu (points de `coverage.md`
cochés), en version `0.1.1` depuis le lot F2. Aucun compte n'a été créé et aucune API appelée avec une clé : les
essais réels viennent à l'étape finale. Un cas enregistré par opération (plus un `404` et un
`429` par service, et cinq cas écrits à la main : trois rejets typés rendus dans un `200`, un
second membre de succès, un champ de succès nul), rejoué par `tests/it/execute.rs` (`recorded_cases_lot_c6_bis`, groupe
propre) ; données et opérations déclarées jouées par `tests/connectors/swan.test.surql`. Libellés
français et anglais écrits à la relecture (glossaire, section `[banque]`) ; nom et description
dans `seeds/connect_i18n.surql`. Le schéma, sous licence MIT, est recopié sans modification avec
sa licence (`specs/swan/partner-schema.gql`, `LICENSE`). Aucun moyen d'authentification, format
déclaré, table, fonction publique ni code d'erreur nouveau ; réglages nouveaux du générateur
(`[graphql]`, CONNECTORS.md §11), sans effet sur les connecteurs existants.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `swan` | Schéma GraphQL SDL de l'API Partner (`swan-io/swan-partner-frontend`, `scripts/graphql/dist/partner-schema.gql`, révision du 2026-12-18, MIT, recopié) | jeton de projet en connexion d'application `client_credentials` (`oauth.swan.io/oauth2/token`, identifiants dans le corps, jeton d'une heure, sans portée), ou jeton d'utilisateur OAuth 2.0 par code (`oauth.swan.io/oauth2/auth`, portées `openid offline`, `idverified` offerte, sans PKCE, jeton de renouvellement remplacé à chaque usage) | 167 dans 16 services (comptes, titulaires, entrée en relation, pièces justificatives, accès aux comptes, utilisateurs, cartes, virements, transactions, mandats, encaissement, dépôt de capital, crédit, exports, webhooks, projet) : 60 lectures, 107 écritures ; 50 exclues avec leur raison | environnement `live-partner` ou `sandbox-partner` en étiquette d'adresse (`https://api.swan.io/{environment}/graphql`) ; résultats de mutation en union ; consentement par redirection ; connexions Relay rendues par arêtes (`{ cursor, node }`) ; essais et « qui suis-je » `project_whoami` et `user_whoami`, un par moyen |

**Mutations à résultat en union.** Swan rend le résultat d'une mutation comme une union : un
membre de succès, ou un rejet typé (`…Rejection`) rendu dans un `200`, sans `errors`. Le
document de chacune des 105 mutations en union sélectionne `__typename` et les seuls membres de
succès (`... on <Succès> { <champ> { … } }`) ; le style `graphql_errors` lit le membre rendu
(`errors.rejection`, lot F2) : un rejet sort en `CONNECT_REMOTE_REJECTED` (détail `status: 200`
et `provider_code` : le nom du type de rejet), jamais un succès ; son libellé n'est ni demandé
ni rendu. La sortie pointe **le champ du succès**. Neuf mutations ont un champ de succès que le schéma admet nul
(consentement d'un remboursement, relevé demandé, par exemple) : la valeur nulle est rendue telle
quelle, c'est un succès. Quatorze succès portent plusieurs champs : la sortie rend celui que
nomme `[graphql.results]` (le paiement, la carte, le consentement), les autres ne sont pas
rendus. `updateAccountSettings`, à deux membres de succès sans champ commun, rend le membre de
succès entier (avec son `__typename`). Les deux
requêtes en union (`ibanValidation`, `creditStatement`) rendent l'union entière avec
`__typename`.

**Consentement par redirection.** 48 mutations rendent l'adresse de consentement `consentUrl`,
directement (`consent { id status consentUrl … }`) ou par l'état de l'objet rendu
(`statusInfo { … on …ConsentPendingStatusInfo { consent { … consentUrl } } }`, état du mandat
pour une source d'alimentation). L'appelant y envoie la personne, dans le navigateur de premier
niveau, puis relit l'objet. Toutes sont marquées sensibles. Le consentement par la signature du
serveur (`grantConsentWithServerSignature`) est exclu.

**Écritures sensibles** (96 sur 107) : tout ce qui déplace de l'argent ou engage le compte —
virements, prélèvements, remboursements, ordres permanents, mandats, sources d'alimentation,
cartes, accès aux comptes, bénéficiaires de confiance, clôture, encaissement, dépôt de capital,
suppressions, abonnements de webhook. Les onze autres écritures demandent un relevé ou un
rappel, ou tiennent un dossier d'entrée en relation ou une pièce justificative. Exclues parce
qu'elles rendent ou portent un secret : numéros et code des cartes (quatre mutations), création
et modification d'un abonnement de webhook et sonde d'un point d'arrivée (secret partagé en
entrée) ; les champs `WebhookSubscription.secret`, `PaymentIntent.secret` et les données de
provisionnement d'une carte ne sont jamais sélectionnés.

Points **à confirmer aux essais réels** : demande de jeton (identifiants dans le corps, absence
de PKCE, portées `openid offline` et `idverified`, rotation du jeton de renouvellement) ; quel
jeton sert quelle opération (jeton de projet pour les lectures et les mutations non sensibles,
jeton d'utilisateur pour les opérations sensibles ; les requêtes de transactions refusent le
jeton d'utilisateur) ; forme des erreurs GraphQL et de leurs codes ; forme d'un rejet rendu sans
fragment (objet vide ou `__typename` seul : les deux donnent `CONNECT_RESPONSE_INVALID`) ; champs
de succès nuls ; fin des listes (`hasNextPage`, `endCursor`) ; débit (non publié : 5 appels par
seconde déclarés par prudence) ; clé d'idempotence (`idempotencyKey`, champ d'entrée de quatre
mutations) ; codes de pays (alpha-3).

## Décisions prises au lot C6 bis, absentes du plan (validées par le CTO le 2026-12-22, délégation)

| Point | Décision |
| :--- | :--- |
| Source | Schéma sous licence MIT (« Copyright (c) 2022 Swan », vérifiée dans le dépôt public) : recopié non modifié avec sa licence (`specs/swan/`) ; version du schéma = date de la révision lue |
| Environnements | `live` et `sandbox` sont un segment du chemin (`/live-partner/graphql`, `/sandbox-partner/graphql`) : une étiquette d'adresse `environment` de source `config`, liste fermée, suffit ; le bac à sable n'est pas reporté |
| Moyens | Les deux moyens existants : `oauth2_client_credentials` (jeton de projet) et `oauth2_code` (jeton d'utilisateur) ; identifiants du client dans le corps (`client_secret_post`) ; PKCE non demandé (non documenté par Swan) ; portées `openid offline` par défaut, `idverified` offerte ; aucune portée par opération (Swan n'en déclare pas) |
| Incarnation | L'en-tête `x-swan-user-id`, qui fait agir un jeton de projet au nom d'un utilisateur, n'est pas repris (ni entrée, ni réglage de connexion) : reporté, soumis au CTO |
| Unions de mutation | Sortie au champ du membre de succès, seul sélectionné ; rejet typé dans un `200` rendu en `CONNECT_REMOTE_REJECTED` avec le nom de son type (`errors.rejection`, lot F2 ; au lot C6 bis : `CONNECT_RESPONSE_INVALID`, sans motif) ; libellé du rejet jamais lu |
| Succès à plusieurs champs | Champ rendu choisi par `[graphql.results]` (14 mutations) : l'objet créé ou le consentement ; les autres champs du succès ne sont pas rendus |
| `updateAccountSettings` | Gardée depuis le lot F2 : deux membres de succès sans champ commun, membre rendu entier ; rejets lus par leur type |
| Champ de succès nul | Rendu tel quel (succès) pour les neuf mutations dont le schéma l'admet ; cas enregistré `refund.null.json` |
| Consentement | Mutations gardées quand `consentUrl` est rendu à l'appelant, directement ou par l'état de l'objet (fragments des implémentations `…ConsentPending…`, type `Consent` toujours développé) ; toutes sensibles ; `grantConsentWithServerSignature` exclue (signature par la clé privée du partenaire : décision de produit soumise au CTO) |
| Exclusions | Parcours sans jeton (`public…`, 15), marquées « Internal Beta - do not use » (4), annoncées « Coming soon » (9), `verifyBeneficiary` (en développement ; son succès rend un jeton à remettre au virement), téléversements par adresse signée (4, précédents d'Abby et de Spendesk), numéros et code des cartes (4, PCI DSS), webhooks à secret en entrée (3), dépréciées (8, automatiques) |
| Champs écartés | Secrets et données de provisionnement d'une carte (`[graphql] omit_fields`) ; identifiant déprécié du bénéficiaire SEPA ; quatre champs de même nom et d'autre forme dans un second fragment d'une même sélection, que GraphQL refuse (écartés par le générateur et notés dans `coverage.md`) |
| Listes | Connexions Relay sans `nodes` : éléments rendus par arêtes `{ cursor, node }`, le nœud développé (`[graphql] edge_nodes`) ; connexions imbriquées non sélectionnées (25 types). Listes sans requête racine (IBAN virtuels, relevés et factures d'un compte, ordres permanents, bénéficiaires de confiance, sources d'alimentation, mandats, transactions d'un compte) : à écrire à la main, reporté |
| Entrées | Scalaires propres au schéma typés en texte (`[graphql.scalars]` : IBAN, BIC, montant, devise, pays, téléphone, numéro de compte) ; pays en texte ordinaire (`[inputs] plain` : codes alpha-3, que la règle alpha-2 déduite du nom refuserait) ; montants en texte, comme Swan les déclare |
| Débit | Non publié : 5 appels par seconde et rafale de 10 par connexion, par prudence |
| Webhooks | Déclencheur `events` (lot F2) : webhook saisi, secret partagé de l'en-tête `x-swan-secret` saisi et vérifié en `shared_token` ; création, modification et sonde d'un abonnement par l'API exclues (secret en entrée) ; lecture, suppression et rejeu des abonnements gardés |
| Générateur | Réglages nouveaux, avec essais pytest : `[graphql] union_results`, `rejections`, `edge_nodes`, `implementations`, `expand`, `omit_fields`, tables `[graphql.results]` et `[graphql.scalars]` ; fusion des champs de même nom entre fragments contrôlée ; chemin d'un cas dont l'adresse de base porte une étiquette d'adresse rendu avec la valeur de `[cases] config`. Sans ces réglages rien ne change : génération des connecteurs dont la description est au dépôt identique |
| Cas écrits à la main | Cinq cas (`close_account.rejection`, `initiate_credit_transfers.rejection`, `update_account_settings.pending` et `.rejection`, `refund.null`), à côté des cas générés |
| Exemples | Aucune donnée personnelle : valeurs « exemple », IBAN documentaire `FR76 3000 6000 0112 3456 7890 189` |
| Catégorie, glossaire | Catégorie `banking` existante ; section `[banque]` ajoutée à `scripts/connect/glossaire.toml` |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification, format déclaré, table, fonction publique ni code d'erreur nouveau |

## Connecteurs du lot C6 : banque et paiement

Trois connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c6`, groupe propre) ; données et opérations déclarées
jouées par `tests/connectors/<id>.test.surql`. Libellés français et anglais écrits à la relecture
(glossaire, section `[encaissement]`) ; noms et descriptions dans `seeds/connect_i18n.surql`. La
description de SumUp, sous licence Apache 2.0, est recopiée avec sa licence (`specs/sumup/`) ;
celles de HelloAsso et de Spendesk ne portent pas de licence et ne sont pas recopiées
(`[source] download` et empreinte dans `coverage.md`). Chaque connecteur a une opération d'essai
appelable sans entrée ; aucun n'a de « qui suis-je ». Aucun moyen d'authentification, format
déclaré ni réglage du générateur nouveau.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `sumup` | OpenAPI 3.0.3 de l'API de SumUp (`developer.sumup.com/openapi.json`, version 1.0.0, Apache 2.0, recopiée) | clé d'API du compte marchand en `Bearer`, ou OAuth 2.0 par code (`api.sumup.com/authorize` et `/token`, identifiants du client dans le corps, sans PKCE, jeton d'une heure et jeton de renouvellement) | 44 dans 10 services (paiements en ligne, clients et moyens de paiement enregistrés, transactions et remboursements, versements, reçus, lecteurs de carte, membres, rôles, compte marchand, ventes) ; 5 exclues (appairage d'un lecteur par son code, code de verrouillage d'un lecteur, traitement d'un paiement par les données de la carte, session Apple Pay, création d'un jeton d'accès du marchand) | Catégorie `payment` ; erreurs par code HTTP (deux formes de corps selon l'âge du point d'accès) ; ventes par le jeton `pagination_token` (`cursor_param`), appartenances par `offset` ; historique des transactions sans pagination déclarée (suite donnée par `links`, en paramètres : `oldest_ref` et `newest_ref` restent des entrées) ; recherche des ventes en `POST` reprise comme une lecture ; portées déclarées en alternatives : aucune exigée, toutes offertes à l'autorisation ; remboursement, paiement sur lecteur, désactivations, membres et rôles sensibles ; essai `membership_list`, « qui suis-je » `merchant_whoami` du moyen OAuth ; adresses, téléphone et numéro fiscal d'exemple remplacés |
| `helloasso` | OpenAPI 3.0.1 de l'API v5 (`api.helloasso.com/v5/swagger/public/swagger.json`) | connexion d'application `client_credentials` (clé d'API d'une association ou d'un partenaire, identifiants dans le corps, jeton de 30 minutes), ou OAuth 2.0 par code avec PKCE S256 pour un partenaire (mire `auth.helloasso.com/authorize`, association liée lue dans `organization_slug` de la réponse du point de jeton) | 32 dans 8 services (paiement Checkout, annuaire, formulaires, commandes et articles vendus, paiements et versements, associations, partenaire, référentiels) ; 4 exclues (remboursement protégé par une authentification forte, 3 opérations dont la réponse porte la clé de signature des notifications) | Catégorie `payment` ; adresse `https://api.helloasso.com/v5` ; listes `{ data, pagination }` par pages `pageIndex` comptées depuis 1 (`page_number`) ; annuaire et associations d'un partenaire rendus entiers (jeton `continuationToken` laissé à l'appelant) ; recherches de l'annuaire en `POST` reprises comme des lectures ; aucune portée (privilèges attribués à la clé par HelloAsso) ; annulation des échéances d'une commande sensible ; essai `organization_category_list` |
| `spendesk` | OpenAPI 3.1 de l'API publique (`developer.spendesk.com/openapi/spendesk-public-api.json`, version 1.0) | clé d'API d'un client en connexion d'application `client_credentials` (identifiants en Basic au point `/v1/auth/token`, jeton d'une heure), ou OAuth 2.0 par code avec PKCE S256 pour un partenaire (`/v1/oauth2/authorize`, `/v1/oauth2/token/create`, jeton de renouvellement d'environ 30 jours remplacé à chaque usage) | 106 dans 14 services (pièces de dépense, règlements et portefeuille, fournisseurs, factures, bons de commande, contrats, cartes, demandes et opérations par carte, plan comptable, axes analytiques et centres de coûts, catégories de dépense, exports comptables, sociétés et utilisateurs, webhooks) ; 19 exclues (points de jeton et d'autorisation, enregistrement d'un client OAuth, serveur MCP, 2 créations de webhook qui rendent leur secret, 4 opérations des téléversements par adresse signée, 2 dépréciées) | Catégories `accounting` et `payment` ; portées de la description exigées par opération, `wallet-summary:read` demandée par défaut ; en-tête `X-Company-Id` en entrée facultative (jeton d'organisation) ; listes de la version 2 par curseur (`cursor_param` avec `has_more`, `body_cursor` pour la recherche des pièces de dépense) ; listes de la version 1 **sans pagination déclarée**, réponse rendue entière (`data` et `meta.pagination.total` : une page après la dernière rend `404`) ; recherches en `POST` reprises comme des lectures ; débit de 15 appels par seconde par connexion (1 000 par minute documentés) ; journal en CSV rendu en texte ; suppressions, écritures des pièces de dépense, invitation et rôle d'un utilisateur, règlements marqués exportés sensibles ; essai et « qui suis-je » `company_whoami` |

L'API de Spendesk ne déplace pas d'argent (elle lit les dépenses et tient leur comptabilité). Les
opérations qui en déplacent sont marquées sensibles : remboursement et paiement sur lecteur de
SumUp, annulation des échéances d'une commande de HelloAsso (le remboursement de HelloAsso est
exclu).

Points **à confirmer aux essais réels** : SumUp — fin de la liste des ventes (jeton
`pagination_token` absent sur la dernière page), portées accordées à une application (`payments`
et `payment_instruments` après vérification par SumUp), corps des erreurs, débit (non publié) ;
HelloAsso — renouvellement du jeton d'une clé d'association (HelloAsso demande d'user du jeton de
renouvellement plutôt que de redemander un jeton par les identifiants ; limites du point de
jeton : 10 appels par 10 secondes, 20 par 10 minutes, 50 par heure), page `pageIndex` suivie
jusqu'à une page vide, forme des listes d'articles vendus (réponse sans schéma), privilèges de la
clé par opération, débit ; Spendesk — corps de la demande de jeton de la clé d'API (la
description ne déclare qu'un corps JSON facultatif), séparateur des portées, portées accordées à
la clé ou à l'application, `hasNextPage` et `nextCursor` des listes de la version 2.

Services prévus au lot C6 **reportés** (ROADMAP, « Compléments du lot C6 ») : Bridge (livré au
lot CM2, après les en-têtes joints du lot M2),
Fintecture (livré au lot CM3, après la signature HTTP du lot M3), Treezor (certificat client TLS),
Powens, Mangopay, Lemonway, HiPay, Lyra (PayZen, Systempay), Monext, Shine et
Agicap (aucune description lisible par machine servie sans compte). Stancer et PayPlug sont
livrés au lot P3. Swan, reporté à ce lot, est
livré au lot C6 bis.

## Décisions prises au lot C6, absentes du plan (validées par le CTO le 2026-12-22, délégation)

| Point | Décision |
| :--- | :--- |
| Périmètre | Trois connecteurs livrés sur dix-huit services visés : les autres sont reportés avec leur raison plutôt que décrits de mémoire |
| SumUp, source | Description sous licence Apache 2.0 : recopiée non modifiée avec sa licence (`specs/sumup/openapi.json`, `LICENSE`) |
| SumUp, données de carte | `PUT /v0.1/checkouts/{checkout_id}` (traitement d'un paiement) exclue : son corps porte le numéro, la date et le cryptogramme de la carte, que Lyxal ne voit jamais (PCI DSS) ; le paiement se fait par la page hébergée de SumUp ou sur un lecteur |
| SumUp, secrets | Création d'un jeton d'accès du marchand exclue (une opération ne rend jamais de secret) ; session Apple Pay exclue (jouée par le navigateur du payeur) |
| SumUp, moyens | Clé d'API et OAuth 2.0 par code, les deux moyens de la description ; la connexion d'application `client_credentials`, documentée mais absente de la description, n'est pas offerte |
| SumUp, portées | Chaque opération déclare des exigences alternatives (clé d'API sans portée, ou portée OAuth) : aucune portée n'est exigée à l'appel, toutes sont offertes à l'autorisation, aucune par défaut (SumUp accorde `payments` et `payment_instruments` après vérification) |
| SumUp, transactions | Aucun style de pagination ne lit `links[rel=next].href` (des paramètres, non une adresse) : historique sans pagination déclarée, références de reprise en entrées |
| SumUp, entrées écartées | `format=csv` des versements et l'en-tête `If-Modified-Since` ne sont pas repris (`[inputs] query_omitted`, `headers_omitted`) : réponses JSON seulement |
| HelloAsso, remboursement | `POST /payments/{paymentId}/refund` exclue : HelloAsso la protège par une authentification forte de la personne (jetons `x-mfa-*` en en-têtes), hors d'un connecteur (précédent : sessions d'authentification forte de Qonto) |
| HelloAsso, secrets | `GET /partners/me` et les deux `PUT` des adresses de notification exclues : leurs réponses portent `signatureKey` ; les suppressions sont gardées (sensibles). Réception des notifications (signature HMAC-SHA256 dans `x-ha-signature`) : déclencheur `notifications` à clé saisie (lot F1) |
| HelloAsso, pagination | Par numéro de page (`pageIndex`) : le jeton `continuationToken` est encore rendu sur la dernière page (la fin est une page vide), ce que `cursor_param` suivrait sans fin ; il reste une entrée. Les trois listes à jeton seul (annuaire, associations d'un partenaire) suivent le jeton jusqu'à la page vide (`stop_on_empty`, lot F1) |
| HelloAsso, articles vendus | Les deux listes d'articles n'ont pas de schéma de réponse : sortie `/data` et pagination écrites d'après la documentation (`[output.operations]`), à confirmer |
| Spendesk, moyens | La clé d'API d'un client est une connexion d'application (`client_credentials`, identifiants en Basic) ; OAuth 2.0 par code pour un partenaire. Les points de jeton, d'autorisation et d'enregistrement d'un client sont exclus des opérations |
| Spendesk, pagination de la version 1 | Une page demandée après la dernière rend `404` et la fin ne se lit que dans `meta.pagination.total`, lu par `pagination.total` (lot F1) : treize listes par pages et le plan comptable par décalage s'arrêtent au total rendu ; `wallet_load_list`, qui ne rend pas de total, reste sans pagination déclarée |
| Spendesk, périmètre | Serveur MCP exclu (autre protocole) ; téléversements par adresse signée exclus avec la création d'une facture reçue, qui en dépend (précédent d'Abby) ; créations de webhook exclues (elles rendent le secret de signature), lectures, modifications et suppressions gardées ; opérations dites expérimentales gardées, leur préfixe écarté des noms ; environnement de démonstration (autre hôte) reporté |
| Spendesk, adresses courtes | Les lectures qui rendent une adresse de téléchargement à durée courte (justificatifs, document d'un bon de commande, fichier d'un contrat) sont gardées : c'est la réponse normale de l'API, à ne pas conserver |
| Spendesk, dates des règlements | `clearedFrom` et `clearedTo` admettent une date ou une date et heure : textes sans format (`[inputs] plain`) |
| Exemples de la description | Exemples contraires au type déclaré corrigés dans les cas (`[cases.input]`), jamais dans le contrôle des entrées : Spendesk donne le corps entier en exemple du tableau qu'il contient (état comptable des pièces de dépense, état des règlements). Adresses de courriel sur un domaine réel, numéro de téléphone, numéro fiscal et jeton de pagination d'exemple de SumUp remplacés (`[cases.replace]`) ; identifiants de marchand, de lecteur et de transaction d'exemple gardés (valeurs publiques de la documentation, sans donnée personnelle) |
| Noms | Tables `[names]` écrites à la relecture dès la première génération : les noms sont stables à partir de `0.1.0` |
| Catégories | Aucune catégorie nouvelle : `payment`, et `accounting` pour Spendesk |
| Glossaire | Section `[encaissement]` ajoutée à `scripts/connect/glossaire.toml` |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification, format déclaré, réglage du générateur, table, fonction publique ni code d'erreur nouveau |

## Connecteurs du lot C5 : social et paie

Trois connecteurs **générés** par `scripts/connect/generate.py` depuis une description publique,
lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`. Aucun compte n'a été
créé et aucune API appelée avec une clé : les essais réels viennent à l'étape finale. Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par
`tests/it/execute.rs` (`recorded_cases_lot_c5`, groupe propre) ; données et opérations déclarées
jouées par `tests/connectors/<id>.test.surql`. Libellés français et anglais écrits à la relecture
(glossaire, section `[rh]`) ; noms et descriptions dans `seeds/connect_i18n.surql`. Aucune des
trois descriptions ne porte de licence : aucune n'est recopiée (`[source] download` et empreinte
dans `coverage.md`). Chaque connecteur a une opération d'essai appelable sans entrée ; aucun n'a
de « qui suis-je ».

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `factorial` | OpenAPI 3.1 de l'API publique (`api.factorialhr.com/oas`, version datée 2026-10-01) | OAuth 2.0 par code avec PKCE S256 (`id.factorialhr.com`, jeton d'entreprise `resource_owner_type=company`, client authentifié dans le corps), ou clé d'API de l'entreprise, en-tête `x-api-key` | 602 dans 38 services (un par module : salariés, contrats, absences, pointage, plannings, paie, rémunération, recrutement, formations, évaluations, dépenses, finance, banque, projets, tâches, documents…) ; 14 exclues (5 opérations des abonnements de webhook, dont les réponses portent le secret `challenge` ; 7 envois `multipart/form-data` ; 1 dépréciée) | Catégorie `hr` ; version de l'API dans l'adresse de base (`/api/2026-10-01/resources`) ; toutes les listes paginées par le curseur `after_id` = `meta.end_cursor` tant que `meta.has_next_page` (`[pagination.operations]` : la description ne déclare pas le paramètre) ; erreurs par code HTTP ; portées par domaine déclarées par opération ; débit de 3 appels par seconde (200 `POST` par minute documentés) ; essai et « qui suis-je » `company_whoami` ; 87 écritures sensibles (suppressions, paie, et 26 nommées : fin de contrat et son annulation, mutation d'entité juridique, approbations et refus, dépenses marquées payées, suppressions par lot) ; téléphones et pays en texte libre (`[inputs] plain`), filtres objets dépliés (`[inputs] deep_object`) ; adresses d'exemple sur des domaines réels remplacées |
| `taleez` | OpenAPI 3.1 de l'API (`api.taleez.com/openapi.json`, version 0.84.1) | clé secrète de l'entreprise, en-tête `X-taleez-api-secret` | 38 dans 11 services (offres d'emploi, candidats, candidatures, viviers, événements, recruteurs, unités, bureaux, propriétés) ; 3 exclues (2 envois de document `multipart/form-data`, 1 dépréciée) | Catégorie `hr` ; chemins sous `/0`, dans l'adresse de base ; listes `{ hasMore, list }` par pages comptées depuis 0 (`page_number`, taille `pageSize`) ; erreurs par code HTTP ; débit d'un appel par seconde (100 par minute documentés) ; essai `job_list` ; téléphone en texte libre ; noms relus (`candidate_pool_add`, `job_application_create`, `candidate_property_value_update`) ; adresses d'exemple remplacées |
| `urssaf_tiers_prestation` | Swagger 2.0 de l'API Tiers de prestation de l'Urssaf (version 1.29.1), publiée par api.gouv.fr (`betagouv/api_gouv_swaggers`) | connexion d'application OAuth 2.0 `client_credentials` (point de jeton `api.urssaf.fr/api/oauth/v1/token`, portée `homeplus.tiersprestations`), après habilitation de l'Urssaf | 3 dans 2 services : inscription d'un particulier, transmission de demandes de paiement, recherche des demandes ; aucune exclue | Catégories `hr` et `public_data` ; adresse `https://api.urssaf.fr/atp/v1/tiersPrestations` ; recherche en `POST` reprise comme une lecture (`[effects]`) ; erreurs lues dans la liste `[{ code, message, description }]` (pointeur `/0/code`) ; inscription et demande de paiement sensibles ; numéro de voie contrôlé par un motif récrit sans anticipation (`[inputs.body_patterns]`) ; dates laissées en texte (exemples en date et heure) ; essai : recherche sans critère ; débit non documenté |

Générateur (CONNECTORS.md §11) : `[inputs.body_patterns]` (`<champ> = "^…$"` : motif d'un champ de
corps, à tout niveau, qui remplace celui de la description ; mêmes contrôles que
`[inputs.patterns]` : ancré, compilé, sans anticipation ni référence arrière ; un champ jamais
rencontré avec un motif arrête la génération) ; des valeurs admises déclarées sur un tableau au
lieu de ses éléments (« `type: array`, `enum: [a, b]`, `items: { type: string }` » : filtres de
Factorial) sont lues comme celles des éléments, et le rapport le note (une énumération de
tableaux reste celle du tableau) ; sortie des connecteurs dont la description est dans le dépôt
inchangée. Aucun format déclaré nouveau.

Points **à confirmer aux essais réels** : Factorial — PKCE accepté d'un client confidentiel,
`after_id` et `meta` sur chaque liste (la description ne déclare pas le paramètre), débit des
lectures ; Taleez — permissions de la clé secrète par opération, corps des erreurs (non décrit) ;
Urssaf — adresse de l'API (la description ne déclare pas d'hôte : point de jeton et chemin
`x-basePathProxy` réunis), identifiants du client dans le corps de la demande de jeton, réponse
de la recherche sans critère (essai), bac à sable.

Services prévus au lot C5 **reportés** (ROADMAP, « Compléments du lot C5 ») : Urssaf Tierce
déclaration — Pajemploi (la description publique ne déclare que des adresses d'autorisation
internes à l'Urssaf), Cesu et auto-entrepreneur (descriptions servies par `portailapi.urssaf.fr`,
injoignable, à un compte habilité) ; Silae, Combo, Edenred, Expensya, N2F,
Skello, Swile (aucune description lisible par machine servie sans compte) ; API DSN et API DPAE
(plan propre, moyen « session »).

## Décisions prises au lot C5, absentes du plan (validées par le CTO le 2026-12-22, délégation)

| Point | Décision |
| :--- | :--- |
| Périmètre | Trois connecteurs livrés sur treize services visés : les autres sont reportés avec leur raison plutôt que décrits de mémoire |
| Urssaf, source | Le portail `portailapi.urssaf.fr` est injoignable : la description lue est la copie publiée par api.gouv.fr (`betagouv/api_gouv_swaggers`), sans licence, non recopiée |
| Urssaf, adresse | La description de Tiers de prestation ne déclare pas d'hôte : l'adresse réunit l'hôte de son point de jeton (`api.urssaf.fr`) et son chemin public (`x-basePathProxy`). Aucune adresse n'est devinée au-delà ; à confirmer aux essais réels. Adresse confirmée depuis par la fiche de l'API sur data.gouv.fr. Aucun environnement de test documenté publiquement |
| Urssaf, Pajemploi | Non fait. La description publique (12 opérations) ne déclare que des flux OAuth par code et implicite à des adresses internes à l'Urssaf (`provider.urssaf.recouv`) : ni le moyen ni les adresses publiques d'autorisation ne sont connus sans le portail |
| Urssaf, un connecteur par API | `urssaf_tiers_prestation`, et non un connecteur `urssaf` : chaque API de l'Urssaf a sa propre habilitation, sa portée et son chemin |
| Urssaf, essai | La seule lecture (`demande_paiement_search`, en `POST`) sert d'essai, appelée sans critère |
| Motif d'un champ de corps | `[inputs.body_patterns]`, réglage nouveau du générateur : le numéro de voie de l'Urssaf porte un motif à anticipation (`(?!^0$)`), que SurrealDB refuse ; `[inputs.patterns]` ne vise que les paramètres |
| Factorial, version | La version datée de l'API (`2026-10-01`) est dans l'adresse de base : une version nouvelle est une régénération |
| Factorial, pagination | Écrite pour chaque liste dont la réponse porte `meta` (`[pagination.operations]`, table tenue par un script de relecture) : la description ne déclare pas `after_id` |
| Factorial, authentification | Jeton d'entreprise (`resource_owner_type=company`) par défaut ; jeton d'utilisateur reporté |
| Factorial, webhooks | Les cinq opérations des abonnements sont exclues : leurs réponses portent le secret `challenge` (une opération ne rend jamais de secret ; précédent de Lucca, Yousign et Abby). Réception vérifiée par l'en-tête `x-factorial-wh-challenge` : reportée |
| Factorial, envois de fichier | Sept opérations `multipart/form-data` exclues (documents, pièces de tâche, messages de recrutement) |
| Taleez, clé | Clé secrète seule : la clé publique (`X-taleez-api-key`), faite pour un navigateur, ne couvre que cinq lectures que la clé secrète couvre aussi |
| Valeurs admises d'un tableau | Factorial déclare 19 filtres ou champs de liste « `type: array`, `enum: […]` » : le générateur lisait la liste comme celle du tableau entier et aurait refusé toute valeur ; il la lit comme celle des éléments (règle `each` du Core), noté dans le rapport |
| Exemples de la description | Exemples contraires au type déclaré corrigés dans les cas (`[cases.input]`), jamais dans le contrôle des entrées : Factorial (textes écrits en nombre ou en booléen, entiers écrits en texte, valeur hors de l'énumération, SIRET refusé par la clé de Luhn, numéros de sécurité sociale remplacés par des zéros : 23 opérations) ; Urssaf (civilité écrite entre guillemets, montants écrits en texte, textes à espace finale) ; adresses d'exemple sur des domaines réels remplacées (`[cases.replace]`) |
| Noms | Tables `[names]` écrites à la relecture dès la première génération (`<module>_<ressource>_<action>` pour Factorial) : les noms sont stables à partir de `0.1.0` |
| Catégories | Aucune catégorie nouvelle : `hr`, et `public_data` pour l'Urssaf |
| Glossaire | Section `[rh]` ajoutée à `scripts/connect/glossaire.toml` |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification, format déclaré, table, fonction publique ni code d'erreur nouveau |

## Connecteurs du lot C4 : facturation électronique

Trois connecteurs **générés** par `scripts/connect/generate.py` depuis la description publiée par
chaque éditeur, lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`.
Aucun compte n'a été créé et aucune API appelée avec une clé : les essais réels viennent à
l'étape finale. Un cas enregistré par opération (plus un `404` et un `429` par service), rejoué
par `tests/it/execute.rs` (`recorded_cases_lot_c4`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français et anglais écrits à la
relecture ; noms et descriptions dans `seeds/connect_i18n.surql`. Aucune des trois descriptions
ne porte de licence : aucune n'est recopiée (`[source] download` et empreinte dans
`coverage.md`). Chaque connecteur a une opération d'essai appelable sans entrée. Les trois
éditeurs sont des plateformes agréées de facturation électronique : leurs opérations de
facturation créent, valident et envoient les factures de l'entreprise par leur plateforme.

| Connecteur | Description | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `axonaut` | OpenAPI 3.0 de l'API v2 (`axonaut.com/api/v2/doc.json`) | clé d'API de l'utilisateur, en-tête `userApiKey` | 136 dans 36 services (sociétés, contacts, opportunités, devis, commandes, factures, paiements, dépenses, fournisseurs, projets, tickets, temps passés…) ; aucune exclue | Catégories `crm` et `accounting` ; page demandée par l'en-tête `page` ; PDF des factures et des bons de commande rendus `{ size, content_type, content_base64 }` ; essai `me_get` (la clé de l'utilisateur que rend la réponse n'est jamais projetée) ; pas de « qui suis-je » ; écritures sensibles ajoutées : `invoice_create`, `contract_forecast_create`, `event_send` ; champs personnalisés `custom_fields` à clés libres (`[inputs] free_objects`) ; nature d'un paiement en entier (libellés « 1: Debit » de la description non repris) ; exemples contraires au type déclaré corrigés dans les cas (`[cases.input]`), adresses d'exemple remplacées ; filtre de liste `custom_fields` (deepObject) non repris ; débit non documenté |
| `sellsy` | OpenAPI 3.0 de l'API v2 (`docs.sellsy.com`, version 2.342.0) | OAuth 2.0 par code avec PKCE S256 (`login.sellsy.com`), ou connexion d'application `client_credentials` ; client authentifié dans le corps | 429 dans 53 services : 428 générées et `staff_whoami` (propre, `keep`) ; 21 exclues (primes dépréciées, `POST /batch` en texte, 11 envois de fichier `multipart/form-data`…) | Adresse `https://api.sellsy.com/v2` ; pagination par recherche de position (`offset` rendu par `pagination.offset`, jamais une entrée) ; listes de requête à crochets `field[]`, `embed[]` (`[inputs] bracket_lists`) ; 51 lectures en `POST` (recherches, calculs, rendus : `[effects]`) ; erreurs au pointeur `/error/context` ; compte extérieur = collaborateur du jeton (`GET /staffs/me`), libellé = son adresse ; 23 écritures sensibles ajoutées (factures, avoirs et acomptes créés ou validés, paiements, signatures électroniques, courriels, collaborateurs et licences, abonnement) |
| `abby` | OpenAPI 3.0 de l'API publique (`api.abby.fr/api-docs/public.json`, version 1.130.0) | clé d'API de l'entreprise (`suk_…`) en `Bearer` | 147 dans 20 services (documents de facturation, factures, devis, acomptes, avoirs, thèmes, catalogue, contacts, organisations, clients, fournisseurs, livres des recettes et des achats, factures électroniques reçues, opportunités, tâches…) ; 19 exclues (10 dépréciées, webhook dont la création rend le secret, 2 anciennes routes de webhook non documentées, 3 routes du livre des achats doublées par `/v3`, 3 téléversements par adresse signée) | Enveloppe paginée `{ docs, hasNextPage, nextPage }` : page suivante `nextPage` tant que `hasNextPage` (`cursor_param` avec `has_more`), `page` et `limit` en entrées (1 et 50 par défaut pour les contacts, que la validation d'Abby exige) ; erreurs au pointeur `/type` ; PDF rendus en binaire, XML d'une facture reçue en texte ; essai `company_me_get` ; pas de « qui suis-je » ; 13 écritures sensibles ajoutées (document finalisé ou envoyé, facture annulée ou marquée payée, devis signé ou refusé, facture finale, récurrence, demande de paiement) ; adresses d'exemple sur des domaines réels et jeton d'exemple d'un document remplacés (`[cases.replace]`), exemples refusés par les règles du Core corrigés (`[cases.input]`) |

Générateur (CONNECTORS.md §11) : `[writes] sensitive` (noms d'écritures ajoutés au point à relire
`sensitive` ; un nom inconnu ou une lecture sont refusés) ; `[inputs] bracket_lists` (liste de
requête déclarée `nom` par la description et écrite `nom[]` ; un paramètre inconnu ou qui n'est
pas une liste est refusé) ; `[inputs] free_objects` (propriétés objets à clés libres, bornées par
leur taille sérialisée au lieu d'être fermées sur le nom d'exemple de la description ; un nom
inconnu est refusé) ; une liste de libellés déclarée pour un entier ou un nombre (aucune valeur
ne se lit comme un nombre : « 1: Debit ») n'est plus reprise comme une énumération de textes, le
type seul est contrôlé et le rapport le note ; sortie des connecteurs existants inchangée. Aucun
format déclaré nouveau.

Points **à confirmer aux essais réels** : Sellsy — fin d'une liste en recherche de position (curseur absent ou vide), `GET /staffs/me` pour une
connexion d'application ; Axonaut — débit ; Abby — `nextPage` sur la dernière page (la
documentation dit de se fier à `hasNextPage`, ce que fait le connecteur), débit.

Services prévus au lot C4 **reportés** (ROADMAP, « Compléments du lot C4 ») : connecteur générique
des plateformes agréées XP Z12-013 (fichiers associés servis à un compte AFNOR seulement ; norme
jamais recopiée), Chorus Pro (livré au lot CM2 pour l'API « Factures », après les en-têtes joints
du lot M2), Tiime, Iopole, Libeo, Esker, Generix, Docoon,
iPaidThat (aucune description lisible par machine servie sans compte, ou portail injoignable).

## Décisions prises au lot C4, absentes du plan (validées par le CTO le 2026-12-22, délégation)

| Point | Décision |
| :--- | :--- |
| Périmètre | Trois connecteurs livrés sur quatorze services visés : les onze autres sont reportés avec leur raison plutôt que décrits de mémoire. Abby, « à vérifier » à l'inventaire, est livré : sa description publique a été trouvée pendant le lot |
| Chorus Pro | Non fait. Ni `composite_key` (non combinable avec un jeton OAuth), ni `[headers]` ou une entrée de configuration (le secret du compte technique serait rangé hors de `lyxal_secrets`) ne couvrent l'en-tête `cpro-account` : besoin d'un moyen combiné, soumis au CTO. Livré au lot CM2, après les en-têtes joints du lot M2 |
| Evoliz | Non fait. La description publique existe (236 opérations), mais le jeton `Bearer` s'obtient par `POST /api/login` avec une clé publique et une clé secrète : moyen « session » (comme INPI RNE), soumis au CTO. Livré au lot CM1, après le moyen `session` du lot M1 |
| Écritures sensibles | `[writes] sensitive`, réglage nouveau du générateur : le générateur ne reconnaît que les suppressions et quelques mots du chemin ; les créations de factures, validations, paiements et envois sont nommés à la relecture |
| Axonaut, champs personnalisés | `[inputs] free_objects`, réglage nouveau : la description ne déclare qu'un nom d'exemple (`customFieldName`), que le générateur lisait comme le seul champ admis ; l'objet est borné par sa taille (65 536 octets sérialisés), ses clés sont celles que l'entreprise a créées |
| Axonaut, libellés d'un entier | La nature d'un paiement est déclarée entière avec la liste « 1: Debit », « 2: Transfer »… : le générateur ne reprend plus une telle liste comme une énumération de textes (aucune valeur ne se lit comme un nombre) et contrôle le type seul ; `company_id` d'une adresse, déclaré « type: id », admis sous tout type JSON (`[inputs] untyped_values`, réglage existant) |
| Exemples de la description | Exemples contraires au type déclaré (code postal, SIRET ou code comptable en nombre ; SIRET, IBAN et BIC refusés par les règles du Core) corrigés dans les cas par `[cases.input]`, jamais dans le contrôle des entrées |
| Sellsy, listes | `[inputs] bracket_lists`, réglage nouveau : Sellsy déclare `field`, `embed`, `only`, `type` et les lit sous `field[]`… ; l'entrée garde le nom simple |
| Sellsy, pagination | Recherche de position (`cursor_param` sur `offset`) plutôt que le décalage numérique que la description déclare aussi : méthode par défaut et recommandée par Sellsy, la méthode numérique s'arrêtant aux 100 000 premiers résultats ; `offset` n'est pas une entrée |
| Sellsy, compte | Le compte extérieur est le collaborateur du jeton (`/staffs/me`) : l'API ne rend pas d'identifiant d'entreprise ; deux collaborateurs d'une même entreprise font deux comptes extérieurs (comme Microsoft) |
| Sellsy, exclusions | Envois de fichier `multipart/form-data` de taille libre et `POST /batch` (corps texte de plusieurs requêtes) exclus ; abonnement de webhook chez Sellsy non tenu (opérations `webhooks` offertes, aucune réception vérifiée) |
| Abby, authentification | Clé d'API seule. OAuth 2.0 des applications tierces reporté : la documentation décrit le flux (code, PKCE S256) sans publier les adresses d'autorisation et de jeton |
| Abby, webhooks | `POST /v2/webhooks` exclu : la réponse porte le secret de signature, rendu une seule fois (une opération ne rend jamais de secret ; précédent de Lucca et Yousign). Lecture, modification, essai et suppression gardés |
| Abby, téléversements | Images d'article et fichiers de thème exclus : l'API rend une adresse signée hors des hôtes déclarés |
| Abby, pagination | `page` et `limit` restent des entrées (Abby les exige, sans valeur par défaut) ; la page suivante remplace `page` ; valeurs par défaut pour `contact_list` seulement, où la description les dit facultatifs à tort |
| Noms | Table `[names]` écrite à la main dès la première génération (préfixes `api_` d'Axonaut, `billing_` d'Abby, créations `…_create` au lieu de `…_update` pour `POST …/{customerId}`) : les noms sont stables à partir de `0.1.0` |
| Règle manquante du Core | « UUID en texte » (la règle `uuid` n'accepte qu'un UUID natif) : remplacée par `regex`, signalée (plan §10.3), non ajoutée |
| Catégories | Aucune catégorie nouvelle : `crm` et `accounting` |
| Débits | Aucun déclaré (aucun des trois éditeurs n'en publie de chiffré) ; `Retry-After` suivi par `lyxal_outbound` |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification nouveau |

## Connecteurs du lot C3 : comptes gratuits

Huit connecteurs **générés** par `scripts/connect/generate.py` depuis la description publiée par
chaque service, lue sans compte, relus (points de `coverage.md` cochés), en version `0.1.0`.
Aucun compte n'a été créé et aucune API appelée avec une clé : les essais réels viennent à
l'étape finale. Un cas enregistré par opération (plus un `404` et un `429` par service), rejoué
par `tests/it/execute.rs` (`recorded_cases_lot_c3`, groupe propre) ; données et opérations
déclarées jouées par `tests/connectors/<id>.test.surql`. Libellés français et anglais écrits à la
relecture (un à un, ou par gabarit pour les familles régulières : territoires du code officiel
géographique, tables de la BDNB) ; noms et descriptions dans `seeds/connect_i18n.surql`. Chaque
connecteur a une opération d'essai appelable sans entrée.

| Connecteur | Description et licence | Authentification | Opérations | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `la_bonne_alternance` | OpenAPI 3.1 de l'API Apprentissage, Licence Ouverte 2.0 : recopiée avec sa licence dans `specs/la_bonne_alternance/` | clé d'API du compte en `Bearer` | 18 dans 6 services (offres, formations, certifications, organismes, géographie, service) | Catégorie `hr` ; pages comptées depuis 0 (`page_index`) ; habilitations d'écriture accordées à l'organisme, non contrôlées par la connexion ; adresse électronique d'exemple remplacée (`[cases.replace]`) ; 1 appel par seconde |
| `judilibre` | OpenAPI 3.0 de la Cour de cassation (`judilibre-search`), sans licence : non recopiée, `[source] download` et empreinte | clé d'API PISTE, en-tête `KeyId` | 7 dans `decisions` ; 1 exclue (export déprécié) | Environnement PISTE en étiquette d'adresse `environment` (`api`, `sandbox-api`, source `config`), écrite à la main dans `connector.json` et gardée par la régénération ; recherche par pages comptées depuis 0 |
| `legifrance` | Swagger 2.0 de la DILA (copie d'api.gouv.fr, citée par data.gouv.fr), Licence Ouverte 2.0 : recopiée dans `specs/legifrance/` | application PISTE, OAuth 2.0 `client_credentials` (`client_secret_post`, portée `openid`) | 61 dans 6 services (consultation, listes, recherche, suggestions, versions, divers) | 52 lectures en `POST` à corps JSON (`[effects]`) ; corps entier rendu pour les listes et recherches ; **adresse de production et point de jeton à confirmer aux essais réels** (la description ne déclare que le bac à sable) |
| `insee_melodi` | OpenAPI 3.0 du portail des API de l'Insee, Licence Ouverte 2.0 : recopiée dans `specs/insee_melodi/` | aucune (plan « libre ») | 13 dans `data`, `catalog`, `references` ; 2 exclues (CSV sans pagination, fichiers entiers) | Filtres `GEO` et `maxResult` (`[inputs] form_objects`) ; page suivante par l'adresse `paging.next` ; JSON demandé (`accept`) ; 20 appels par seconde |
| `insee_series` | OpenAPI 3.0 du portail (BDM), sans licence : non recopiée | aucune (plan « Api BDM ») | 4 dans `series`, `dataflows`, `structures` | Réponses SDMX-ML (XML) rendues en texte ; cas enregistrés à corps fictif tiré du schéma ; barre oblique finale de `/data/{dataflow}/` ; nombres d'observations en entiers ; essai : liste de codes `CL_PERIODICITE` par défaut ; 1 appel par seconde |
| `insee_metadonnees` | OpenAPI 3.1 du portail (API Métadonnées V2), sans licence : non recopiée | aucune (plan « Public ») | 99 dans `geography` (90), `structures`, `concepts`, `classifications` ; 6 exclues (réponses décrites par des schémas extérieurs non publiés) | Code officiel géographique : 20 types de territoires, leurs prédécesseurs, successeurs, projections, ascendants et descendants à une date ; motifs des codes repris de la description |
| `webstat` | Description de l'API Explore v2.1 d'Opendatasoft publiée par le portail, « Copyright Opendatasoft » : non recopiée | clé d'API, paramètre `apikey` | 7 dans `catalog`, `datasets` ; 9 exclues (exports) | Mêmes réglages que les portails Opendatasoft du lot C2 |
| `bdnb` | OpenAPI 3.0 de l'API BDNB Open (portail Gravitee de la BDNB), sans licence : non recopiée | aucune (plan « Open ») | 53 dans `tables`, `buildings`, `metadata`, `autocomplete` ; 22 exclues (7 tuiles, géocodage à clé, 5 tables dépréciées, 9 tables de plus de 64 colonnes) | Tables PostgREST : chaque colonne est un filtre « opérateur.valeur » en texte (`[inputs] plain` pour les SIREN, SIRET et dates) ; pages par `limit` et `offset` (compté depuis 0) ; 2 appels par seconde |

Générateur (CONNECTORS.md §11) : `[inputs] form_objects` (paramètre de requête objet de style
`form` éclaté : une entrée par membre simple déclaré, au nom du membre) ; format de date écarté
pour les noms de `[inputs] plain` ; schéma `type: date` lu comme un texte au format date ; sortie des
connecteurs existants inchangée. Aucun format
déclaré nouveau.

Services prévus au lot C3 **reportés** (ROADMAP, « Compléments du lot C3 ») : Météo-France
(descriptions sans hôte, réponses de succès non décrites, en-tête de la clé non documenté sans
compte), France Travail et La Poste (descriptions servies à un compte du portail seulement).
Evoliz (lot C4), Alma (lot C6) et INPI RNE (lot C3 bis), reportés à ces lots, sont livrés au lot
CM1 (« Connecteurs Evoliz, Alma et INPI RNE »).

## Décisions prises au lot C3, absentes du plan (validées par le CTO le 2026-12-21, délégation)

| Point | Décision |
| :--- | :--- |
| Légifrance, adresse | La description officielle ne déclare que le bac à sable de PISTE. Le connecteur vise la production (`api.piste.gouv.fr/dila/legifrance/lf-engine-app`, jeton `oauth.piste.gouv.fr/api/oauth/token`) : hôte de production de PISTE donné par la Cour de cassation pour Judilibre, chemin et point de jeton repris de clients publics de l'API, **à confirmer aux essais réels** (portail PISTE injoignable le 2026-12-21) ; bac à sable au choix de la connexion |
| PISTE, authentification | Légifrance par `client_credentials` (programme France) alors que la description déclare les flux implicite et par code du bac à sable ; Judilibre par la clé `KeyId` seule, que sa description déclare, l'adresse de jeton ne suivant pas l'étiquette d'environnement |
| INSEE | Trois connecteurs (`insee_melodi`, `insee_series`, `insee_metadonnees`) plutôt qu'un : trois API du portail, trois adresses, trois descriptions ; accès libre sans compte (plans sans clé du portail), contrairement à l'inventaire qui prévoyait un compte |
| Melodi, filtres | Objets de requête de style `form` éclatés en leurs membres déclarés (`[inputs] form_objects`, réglage nouveau du générateur, sans effet sans lui) ; filtres par dimension à noms libres reportés |
| BDNB, filtres | Colonnes filtrées « opérateur.valeur » : texte libre, sans règle d'identifiant ni format de date (`[inputs] plain`, étendu au format de date) ; tables de plus de 64 colonnes exclues plutôt que la limite des paramètres de requête relevée |
| Métadonnées Insee | Six opérations exclues plutôt que décrites de mémoire (schémas extérieurs non publiés) ; motifs de codes à alternatives non ancrées repris tels quels de la description, le service restant juge ; dates de projection déclarées `type: date` (type inconnu d'OpenAPI) lues comme des textes au format date (générateur) |
| Réponses XML | Séries BDM rendues en texte (aucune lecture du SDMX) ; cas enregistrés à corps fictif JSON, comme pour toute réponse générée |
| Catégories | Aucune catégorie nouvelle : `public_data`, et `hr` pour La bonne alternance |
| Débits | Déclarés au niveau de l'installation pour les accès sans clé (limite par adresse) : Melodi 20 par seconde, BDM 1, Métadonnées 100, BDNB 2 ; La bonne alternance 1 par connexion ; PISTE et Webstat non déclarés |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification nouveau |

## Connecteurs du lot C2 : administrations ouvertes, sans compte

Seize connecteurs **générés** par `scripts/connect/generate.py` depuis la description publiée par
chaque service, relus (points de `coverage.md` cochés), en version `0.1.0` (`api_carto` et
`geoplateforme` en `0.1.1` : motifs des codes de la Corse et des longitudes négatives), catégorie
`public_data`, moyen `none` seul (aucun identifiant, aucune clé : `[auth] entries`, `[cases]
auth = "none"`). Un cas enregistré par opération (plus un `404` et un `429` par service), rejoué
par `tests/it/execute.rs` (`recorded_cases_lot_c2`, groupe propre ; connexion `none` créée par
`fn::connect_connection_create` puis activée) ; données et opérations déclarées jouées par
`tests/connectors/<id>.test.surql`. Libellés français et anglais écrits un à un ; noms et
descriptions dans `seeds/connect_i18n.surql`. Chaque connecteur a une opération d'essai appelable
sans entrée (activation d'une connexion).

| Connecteur | Description et licence | Opérations | Points propres |
| :--- | :--- | :--- | :--- |
| `recherche_entreprises` | OpenAPI de l'API Recherche d'entreprises (DINUM), licence MIT : recopiée avec sa licence dans `specs/recherche_entreprises/` | 3 dans `companies` : `company_search`, `company_near_point_search`, plus `service_check` (propre, `keep`) | Essai : recherche fixe d'une entreprise (la recherche exige un critère) ; pages par `page` ; 7 appels par seconde par adresse IP (`level = "installation"`) |
| `api_geo` | Swagger 2.0 de l'API Géo (`geo.api.gouv.fr/definition.yml`), sans licence : non recopiée, `[source] download` et empreinte | 13 dans 5 services (communes, communes associées et déléguées, EPCI, départements, régions) | Listes `fields`, `type`, `zone` en textes à virgules (`[inputs] comma_lists`) ; SIREN d'une commune contrôlé par la clé de Luhn ; essai : `region_list` ; 50 appels par seconde |
| `geoplateforme` | Trois descriptions OpenAPI de l'IGN réunies (géocodage et autocomplétion sous Licence Ouverte 2.0, recherche sans licence) : non recopiées | 11 dans 3 services (`geocoding`, `completion`, `search`) ; 12 exclues (géocodage par lot `multipart/form-data`, projets asynchrones à jeton d'un compte) | Adresse réunie `https://data.geopf.fr`, chemins préfixés `/geocodage`, `/geocodage/completion`, `/recherche` ; recherche dans un index par `POST` en lecture (`[effects]`) ; coordonnées `lonlat` et emprise `bbox` de l'autocomplétion acceptées à l'ouest de Greenwich (`[inputs.patterns]`) ; essai : capacités du géocodage ; 50 appels par seconde |
| `api_carto` | Six descriptions OpenAPI 3.1 des modules de l'API Carto de l'IGN, sans licence : non recopiées | 38 dans 6 services (cadastre, codes postaux, urbanisme et servitudes, limites administratives, espaces naturels, RPG) : 37 générées, plus `service_check` (propre) | Essai : communes d'un code postal fixe (chaque opération générée exige une géométrie ou un code, ou rend la France entière) ; géométries GeoJSON en texte ; pages `_start` / `_limit` laissées à l'appelant (aucun indicateur de fin) ; codes de la Corse acceptés (`[inputs.patterns]` : code INSEE `^(?:\d{5}\|2[AB]\d{3})$`, département `^(?:\d{2}\|2[AB])$`, l'API refusant les départements à trois chiffres : outre-mer en `97` et commune à trois chiffres) |
| `jours_feries` | OpenAPI YAML de l'API Jours fériés (`calendrier.api.gouv.fr`), sans licence : non recopiée | 2 dans `holidays` | Zone `metropole` par défaut (`[inputs.defaults]`) : essai sans entrée ; chemins `/{zone}.json` et `/{zone}/{annee}.json` (extension jointe au paramètre) |
| `bodacc`, `boamp`, `journal_officiel`, `annuaire_administration`, `open_urssaf`, `data_economie`, `info_financiere` | Description de l'API Explore v2.1 d'Opendatasoft publiée par chaque portail (identique d'un portail à l'autre hors adresse), « Copyright Opendatasoft » : non recopiée, `[source] download` par portail | 7 chacun dans 2 services (`catalog`, `datasets`) : jeux de données, facettes, enregistrements, enregistrement, pièces jointes ; 9 exclues (exports de fichiers entiers : CSV, Parquet, GPX, DCAT, formats au choix) | Un connecteur par portail (adresse fixe : BODACC et BOAMP sur `*-datadila.opendatasoft.com`, BALO et annonces des associations sur `journal-officiel-datadila.opendatasoft.com`, annuaire sur `api-lannuaire.service-public.gouv.fr`, `open.urssaf.fr`, `data.economie.gouv.fr`, `www.info-financiere.gouv.fr`) ; filtres ODSQL ; pages par `offset` ; erreurs au pointeur `/error_code` ; essai : `dataset_list` |
| `data_ademe`, `data_laposte` | Description de l'API Data Fair publiée par chaque instance (`data.ademe.fr`, `data.laposte.fr`), sans licence : non recopiée | 17 chacun dans 3 services (`catalog`, `datasets`, `lines`), périmètre `[scope]` des lectures publiques ; 62 exclues (écritures, administration, applications, fichiers entiers, historique et droits, recherches des données de référence mal décrites) | Jeu de données en entrée `id` (RGE : `liste-des-entreprises-rge-2` ; DPE des logements existants : `meg-83tjwtg8dyz4vv7h1dqe` ; codes postaux : `laposte-hexasmal`) ; lignes par pages à l'adresse complète `next` (`[pagination.operations]`) ; agrégations ; essai : `catalog_dataset_list` |
| `mon_entreprise` | OpenAPI de l'API REST de Mon entreprise (Urssaf), sans licence : non recopiée | 6 dans `api` | Évaluations publicodes `POST /evaluate` et `POST /modeles/{modele}/evaluate` en lecture ; règles du modèle général, `as` ou `ti` ; essai : `rule_list` (1,3 Mo) |
| `rnb` | OpenAPI du Référentiel national des bâtiments (`rnb-api.beta.gouv.fr/api/alpha/schema/`), sans licence : non recopiée, `[source] download` et empreinte | 18 dans 2 services (`buildings`, `ogc`) ; 11 exclues (écritures et double facteur d'un compte RNB, connexion par mot de passe) | Chemins de Django REST Framework à barre oblique finale (`[paths] trailing_slash`, `http.trailing_slash`) ; listes de bâtiments par pages à l'adresse complète `next` ; emprises `bbox` en texte `a,b,c,d` contrôlé (`[inputs] comma_lists`, `[inputs.patterns]`), paramètre obsolète `bb` non repris ; essai : page d'accueil OGC |

Générateur (CONNECTORS.md §11) : descriptions réunies d'un même hôte à chemins différents (adresse
au plus long chemin commun, chemins préfixés), extension collée à un paramètre de chemin
(`{annee}.json`), `[inputs.defaults.<opération>]` (valeur par défaut d'un paramètre, opération
d'essai sans entrée), codes de réponse YAML entiers ramenés au texte, listes de requête Swagger
2.0 (`collectionFormat`) converties en `style: form`, motif d'un paramètre remplacé
(`[inputs.patterns]`, motif ancré contrôlé à la génération), barre oblique finale des chemins
gardée (`[paths] trailing_slash`) ; sortie des connecteurs existants inchangée. Format déclaré :
`http.trailing_slash` (booléen, chemin non vide) ajoute la barre finale, posée par le transport
(segment vide ajouté à l'adresse par `ConnectClient`, jamais reçu d'une description : un segment
vide, `.` ou `..` reste refusé par `RequestDescription` et par le contrôle du paquet ; jamais avec
une adresse complète de page suivante). Rejeu (`tests/it/execute.rs`) : connexion `none` sans
identifiant.

Services du programme France prévus au lot C2 **reportés** (inventaire, ROADMAP) : Gels des avoirs (hôte `gels-avoirs.dgtresor.gouv.fr`
injoignable le 2026-12-21, connexion coupée), Sitadel (aucune description lisible par machine :
documentation de l'API DiDo introuvable, absente des services de data.gouv.fr), Cadastre d'Etalab
(fichiers et archives entiers, au-delà de la taille de réponse permise), géocodage par lot et
asynchrone de la Géoplateforme, exports de fichiers des portails Opendatasoft et fichiers des
instances Data Fair.

## Décisions prises au lot C2, absentes du plan (validées par le CTO le 2026-12-21, délégation)

| Point | Décision |
| :--- | :--- |
| Portails Opendatasoft | Un connecteur par portail plutôt qu'un connecteur à adresse paramétrée : une étiquette d'adresse ne remplace qu'un label DNS ou un segment de chemin, les portails ont des domaines propres (sous-domaines `opendatasoft.com` et domaines `gouv.fr`), et un suffixe d'hôte commun (`gouv.fr`) serait trop large ; description téléchargée de chaque portail (identique hors adresse) |
| BALO | Le portail `balo-datadila.opendatasoft.com` ne répond plus (`404`) : le BALO et les annonces des associations sont servis par `journal-officiel-datadila.opendatasoft.com` (connecteur `journal_officiel`) |
| Instances Data Fair | Même choix que les portails Opendatasoft : un connecteur par instance (ADEME, La Poste) ; data.laposte.fr par Data Fair plutôt que par l'ancien portail `datanova` (certificat auto-signé) ; jeux de données nommés par l'entrée `id` plutôt qu'une opération par jeu |
| Exports et fichiers | Exports Opendatasoft, fichiers bruts, convertis, entiers et pièces jointes de Data Fair exclus : fichiers entiers, au-delà de la taille de réponse permise (4 Mio) ; les données se lisent par pages |
| Opérations d'essai | Opération écrite à la main gardée par `keep` quand aucune opération générée n'est appelable sans entrée (`recherche_entreprises`, `api_carto`) ; valeur par défaut d'un paramètre (`[inputs.defaults]`) quand une valeur neutre existe (`jours_feries` : `metropole`) |
| Géoplateforme | Trois descriptions d'un même hôte réunies en un connecteur, chemins préfixés par le chemin de leur adresse (réglage général du générateur, sans effet sur les connecteurs existants) ; projets de géocodage asynchrone exclus : jeton de projet `Token …` dans `Authorization` (moyen absent) et compte nécessaire |
| Pagination | Adresse complète de la page suivante (`next` de Data Fair) déclarée en `next_url` au lieu du curseur `after` proposé ; API Carto : `_start` / `_limit` laissés à l'appelant (aucun indicateur de fin de liste, taille par défaut non documentée) |
| RNB | Barre oblique finale (le service répond `301` sans elle) : booléen `http.trailing_slash` du format déclaré plutôt qu'un segment final vide (validé par le CTO le 2026-12-21, délégation) ; lectures ouvertes seules, jetons de compte pour les écritures hors du lot |
| Motifs des entrées | Motif d'un paramètre de la description remplacé par `[inputs.patterns]` (par nom de paramètre, motif ancré `^…$`, compilé, sans anticipation ni référence arrière ; paramètre inconnu refusé à la génération) : codes INSEE et de département de la Corse (`2A004`, `2A`, `2B`) refusés par les motifs à chiffres seuls de l'API Carto, longitudes négatives (Bretagne, Antilles, Guyane) refusées par les motifs de l'autocomplétion de la Géoplateforme (validé par le CTO le 2026-12-21, délégation) |
| Licences | Recherche d'entreprises (MIT) recopiée avec sa licence ; descriptions sous Licence Ouverte 2.0 (géocodage et autocomplétion de l'IGN) non recopiées, comme les autres : une seule spécification lue par connecteur, les trois de la Géoplateforme n'étant pas toutes sous licence |
| Débits | Déclarés au niveau de l'installation (limite par adresse IP du service) quand la documentation les donne : Recherche d'entreprises 7 par seconde, API Géo et Géoplateforme 50 par seconde ; les autres non déclarés |
| Primitives | Aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound` ; aucun moyen d'authentification nouveau |

## Connecteurs du lot C1 : PayFit, Lucca, Yousign, Dropcontact, INSEE Sirene

Cinq connecteurs **générés** par `scripts/connect/generate.py` (réglages
`connectors/<id>/generate.toml`, rapports `coverage.md` hors du paquet) depuis la description
publiée par chaque service, relus (points de `coverage.md` cochés), en version `0.1.0` (`lucca` et
`insee_sirene` en `0.1.1` : filtres à virgules, rang compté depuis 0). Un cas
enregistré par opération (plus un `404` et un `429` par service), rejoué par `tests/it/execute.rs`
(`recorded_cases_lot_c1`, groupe propre) ; données, opérations déclarées et fonctions propres
jouées par `tests/connectors/<id>.test.surql`. Libellés français écrits un à un (`[labels_fr]`),
libellés anglais relus quand la description les rend mal (`[labels_en]` : drapeaux, tirets).

| Connecteur | Description et licence | Opérations | Authentification | Points propres |
| :--- | :--- | :--- | :--- | :--- |
| `payfit` | OpenAPI de l'API Partner (`developers.payfit.io`), sans licence : non recopiée, `[source] download` et empreinte | 30 dans 4 services (`company`, `contracts`, `collaborators`, `absences`) : 29 générées, plus `company_whoami` (propre) ; 3 exclues (2 réservées aux partenaires, 1 `multipart/form-data`) | Clé d'API (Bearer) | Essai et « qui suis-je » : entreprise de `config.company_id` (saisie à la création, contrôlée par `fn::validation_regex`) ; pages par `nextPageToken` (`meta.nextPageToken`) ; bulletins, documents, fichiers de paiement et écritures comptables en sortie binaire (`[output] binary`) ; 20 appels par seconde |
| `lucca` | OpenAPI `2024-11-01` (`developers.luccasoftware.com`), licence Apache 2.0 : recopiée avec le texte de la licence dans `specs/lucca/` | 75 dans 7 services (organisation, collaborateurs, contrats et postes, attributs, référentiels, taxonomies, webhooks et événements) : 74 générées, plus `account_whoami` (propre) ; 4 exclues (lecture d'un fichier par son jeton propre, portrait déprécié, envoi `multipart/form-data`, création d'un point d'arrivée de webhook qui rend son secret de signature) | Connexion d'application `client_credentials` au point de jeton commun de Lucca (`accounts.world.luccasoftware.com`, client en `client_secret_post`, aucune portée demandée) | Adresse à étiquette `https://{account}.ilucca.net` (compte : étiquette DNS ; environnements `ilucca-test.net` et `ilucca-demo.net` reportés) ; en-tête `Api-Version` fixé ; pages par `page` (`links.next.cursor`), et par l'adresse complète `links.next.href` pour 5 listes ; `PUT` en `_replace`, `PATCH` en `_update` ; « qui suis-je » : hôte de l'adresse rendue par Lucca, contrôlé contre les domaines déclarés |
| `yousign` | OpenAPI de l'API v3 (`developers.youtrust.com`, ancienne adresse `developers.yousign.com` redirigée), licence propriétaire : non recopiée, `[source] download` et empreinte | 162 dans 7 services (demandes de signature, modèles et parcours, cachets électroniques, vérifications, contacts, organisation et réglages, archives) ; 17 exclues (7 dépréciées, 6 `multipart/form-data`, 4 abonnements de webhook dont la réponse porte le secret de signature) | Clé d'API (Bearer) | Adresse à étiquette `https://{environment}.yousign.app/v3` (`api` ou `api-sandbox`) ; pages par `after` (`meta.next_cursor`) ; erreurs au pointeur `/type` ; documents signés, pistes d'audit et archives en sortie binaire ; essai : `workspace_list` ; 3 appels par seconde |
| `dropcontact` | OpenAPI (`developer.dropcontact.com`), sans licence : non recopiée | 6 dans 2 services (`enrich`, `account`) | Clé d'API (en-tête `X-Access-Token`) | Essai : solde de crédits ; champs d'adresse, pays et téléphones des contacts à enrichir en texte libre (`[inputs] plain`) |
| `insee_sirene` | OpenAPI de l'API Sirene 3.11 (YAML, portail des API de l'Insee) ; la Licence Ouverte 2.0 couvre les données, pas la description : non recopiée | 8 dans 3 services (unités légales, établissements, service) | Clé d'API (en-tête `X-INSEE-Api-Key-Integration`) | Recherches `POST /siren` et `POST /siret` en lecture (`[effects]`) ; pages par `debut` ou `curseur` laissées à l'appelant (le curseur suivant égale le curseur courant en fin de liste) ; 1 appel par seconde (30 par minute documentés) |

Générateur (CONNECTORS.md §11) : `[inputs] plain` (noms sans règle d'identifiant déduite du nom),
`[cases.replace]` (textes d'exemple remplacés par des textes fictifs, texte absent refusé),
`[output] binary` (réponse non textuelle rendue `{ size, content_type, content_base64 }`),
`[source] suffix` de `spec_watch.py` (adresse sans extension), dates YAML gardées en texte, hôte à
étiquettes jamais rangé dans `hosts.exact`, configuration des cas d'une connexion OAuth
(étiquettes d'adresse). Rejeu (`tests/it/execute.rs`) : une connexion OAuth reçoit les valeurs
d'étiquettes du cas (`address`).

Services du lot C1 **reportés** (inventaire, colonne « Lot » ; ROADMAP) : plateformes agréées
(norme AFNOR XP Z12-013 payante), Chorus Pro et annuaire du portail public de facturation
(descriptions sur PISTE seulement, comptes nécessaires), Cegid et EBP (portails sur inscription),
Sage (portail inaccessible, Sage 50 et 100 sans API publique),
Sellsy (449 opérations, OAuth 2.0 PKCE : lot suivant) et
Procore (plus de 3 000 opérations : PR propre).

## Décisions prises au lot C1, absentes du plan (validées par le CTO le 2026-12-21, délégation)

| Point | Décision |
| :--- | :--- |
| Taille du lot | 5 connecteurs sur 15 : les 8 services sans description publique lisible par machine ou derrière un compte sont reportés avec leur raison ; Sellsy et Procore, décrits mais volumineux, sont reportés au lot suivant pour garder la PR relisible |
| PayFit | OAuth 2.0 des partenaires non offert (programme partenaire ; compte lisible seulement par l'introspection, jeton dans le corps) : clé d'API seule ; entreprise saisie à la création (`config.company_id`) ; webhooks Svix (sur demande à PayFit) : déclencheur `events` à secret saisi (lot F1) |
| Lucca | Comptes `.ch` et bacs à sable (`*.sandbox.<serveur>.luccasoftware.com`) reportés ; aucune portée demandée au jeton (celles du client d'API) ; « qui suis-je » par l'hôte de l'adresse que Lucca rend (aucune route ne nomme le compte) ; création d'un point d'arrivée de webhook exclue (la réponse rend le secret de signature, comme Yousign) ; webhooks (points d'arrivée tenus en Rust et réception) et interrogation des collaborateurs par `lastUpdatedAt` reportés |
| Yousign | Abonnements de webhook exclus (secret de signature `secret_key` dans la réponse) ; abonnement tenu en Rust reporté, avec la réception (`X-Yousign-Signature-256` : `hmac` à préfixe `sha256=`, déjà offert) ; envoi de document `multipart/form-data` (remplacement, cachet, archive, logo) reporté (encodeur `multipart_form_data` en fonction propre) ; environnement par étiquette d'adresse plutôt que deux connecteurs |
| Dropcontact | Pas de « qui suis-je » (aucune route ne rend le compte) ; webhook de résultat sans signature documentée : non reçu |
| INSEE Sirene | API 3.11 seulement ; V4 en essai (officielle à la mi-2027) reportée ; pagination non déclarée (fin de liste par curseur égal) ; aucune interrogation |
| Rejeu des connexions d'application | Les cas d'une connexion `client_credentials` (Lucca) sont rejoués comme une connexion OAuth à jeton rangé : la demande de jeton au point déclaré est couverte par `tests/it/addresses.rs` |
| Données personnelles des exemples | Noms, adresses électroniques, numéros de sécurité sociale, lignes de lecture automatique de pièces d'identité et téléphones des descriptions remplacés par des valeurs fictives (`[cases.replace]`) ; adresses et numéros d'entreprises (sièges des éditeurs) gardés |
| Valeurs sans type | Réglage général `[inputs] untyped_values` du générateur (Lucca : valeur d'un attribut de collaborateur, texte, nombre ou objet) : tout type JSON admis par `allowed_types` du Core au lieu d'un objet ou d'une liste bornés ; sans effet sur les connecteurs qui ne le demandent pas |
| Cas aux entrées contraintes | Exemples absents remplacés par `[cases.input]` quand le motif de l'entrée refuse la valeur d'exemple (`date` des périodes de paie de PayFit, `id` des définitions d'attributs de Lucca) |
| SIRET des entrées | Règle `siret` du Core remplacée par le générateur par la clé de Luhn sur 14 chiffres (`luhn`, même contrôle) : la règle `siret` rend le numéro décomposé en objet, envoyé tel quel au fournisseur (INSEE Sirene, Dropcontact, connecteur d'essai `test_openapi`) ; même défaut latent de `vat_number_fr`, utilisée par aucun connecteur, signalé |
| Motifs à anticipation | Motif « sans espace en tête ni en fin » `^(?!\s)[…]+(?<!\s)$` (Yousign), refusé par les expressions de SurrealDB, réécrit par le générateur sans anticipation, à l'identique ; toute autre anticipation reste un point à relire |
| Catégories | Nouvelles catégories `hr` (ressources humaines et paie), `public_data` (données publiques) et `signature` (signature électronique), libellées dans `seeds/connect_i18n.surql` |
| Primitives | Aucune ajoutée au Core ni à `lyxal_crypto` |
| Bornes des entiers lus en texte (correction de relecture, validée par le CTO le 2026-12-21, délégation) | `[inputs] integers` garde les bornes `minimum` et `maximum` du schéma texte de la description ; sans borne déclarée, `[inputs.integer_bounds]` (nouveau réglage général) les donne, sinon entier positif comme avant. INSEE Sirene : `debut` compté depuis 0 (`debut: 0` n'est plus refusé en `CONNECT_INPUT_INVALID`) et `nombre: 0` admis, maximums de `GET /siret` (10 000 et 200 000) gardés ; `insee_sirene` en `0.1.1`. Qonto (seul autre connecteur à `integers`, sans borne déclarée) reproduit à l'identique |
| Filtres à plusieurs valeurs de Lucca (correction de relecture, validée par le CTO le 2026-12-21, délégation) | `[inputs] comma_lists` activé : filtres `style: form` sans `explode` (identifiants, adresses, codes de pays, statuts), `sort` et `include` envoyés en un seul paramètre `id=1,2` au lieu de `id=1&id=2` ; entrée texte (`"123,456"`), valeurs contrôlées par Lucca (énumérations et 100 valeurs au plus non contrôlées à l'entrée) ; plages `*.between` déjà en texte, inchangées. Générateur : aucune règle d'identifiant déduite du nom d'une liste à virgules (`countryCode` en code ISO 3166 alpha-3 n'est pas un `country_code_iso2`), exemple de liste écrit `a,b` dans les cas ; Microsoft reproduit à l'identique. `lucca` en `0.1.1` (version calculée par le générateur : changement de type d'entrée compté comme modification compatible) |

## Connecteurs du lot B, PR B3 : Qonto, Pennylane, Shopify

Trois connecteurs **générés** par `scripts/connect/generate.py` (services complets), relus (points
de `coverage.md` cochés après relecture), complétés par quelques opérations écrites à la main
(`keep` de `generate.toml`, fonctions `connectors/<id>/functions/<id>.surql`), enregistrés au
catalogue par la release (`QONTO`, `PENNYLANE`, `SHOPIFY` dans `RELEASE_CONNECTORS`). Un cas
enregistré par opération (et un `404` et un `429` par service), rejoué par `tests/it/execute.rs` ;
fonctions propres jouées par `tests/connectors/<id>.test.surql`. Aucune des trois spécifications
ne porte de licence : aucune n'est recopiée dans le dépôt.

| Connecteur | Spécification (licence) | Opérations | Moyens | Déclencheurs |
| :--- | :--- | :--- | :--- | :--- |
| `qonto` | 215 blocs OpenAPI 3.1.1 des pages de la référence Business API (`docs.qonto.com`, index `llms.txt` ; aucune licence déclarée : **non recopiés**, aucune adresse unique, empreinte `sha256:6925e56b…` du répertoire notée dans `coverage.md`) | 185 (183 générées, 2 à la main), 35 services ; 15 exclues avec leur raison | OAuth 2.0 (client en `client_secret_post`, sans PKCE, `offline_access`), clé d'API `identifiant:clé secrète` dans `Authorization` (`composite_key`) ; erreurs propres (`errors[0].code`) | `events` (abonnement `qonto_webhook_subscription`, `X-Qonto-Signature` `t=…,v1=…` sur `<t>.<corps>`, secret rendu par Qonto) ; interrogation `transactions` (`transaction_changes`) |
| `pennylane` | OpenAPI 3.0.1 « Company V2 » 2.0 (`pennylane.readme.io/openapi/accounting.json` ; aucune licence déclarée : **non recopiée**, `[source] download` et empreinte `sha256:48e6709e…` notée) | 175 (173 générées, 2 à la main), 29 services ; 14 exclues (`multipart/form-data`) | OAuth 2.0 (client en `client_secret_post`, sans PKCE, adresse de révocation), jeton d'entreprise (Bearer) ; erreur au pointeur `/code` | `events` (abonnement `pennylane_webhook_subscription`, `X-Pennylane-Signature` `t=…,v1=…`, secret rendu par Pennylane) ; interrogation `changes` (`changelog_changes`, 11 ressources) |
| `shopify` | Schéma d'introspection de l'API GraphQL d'administration `2026-10` (aucune licence déclarée : **non recopié**, empreinte `sha256:11f13f39…` notée) | 754 (753 générées, 1 à la main), 42 services ; 82 exclues (74 dépréciées, 5 qui rendent un secret, 1 qui en demande un) | Jeton d'application personnalisée et OAuth 2.0 par boutique (adresses `https://{shop}.myshopify.com/admin/oauth/…`, étiquette d'adresse `shop`, portées séparées par des virgules, client en `client_secret_post`, sans PKCE), jeton posé dans `X-Shopify-Access-Token` ; style d'erreur `graphql_errors` | `events` (abonnement `shopify_webhook_subscription` par sujet, `X-Shopify-Hmac-Sha256` en Base64, secret de l'application saisi, `X-Shopify-Webhook-Id`, sujet `X-Shopify-Topic`) |

Opérations écrites à la main :

* **Qonto** : `organization_whoami` (`GET /v2/organization` ; compte extérieur = organisation,
  libellé : raison sociale, sinon identifiant lisible) et `transaction_changes` (transactions d'un
  compte bancaire filtrées par `updated_at_from` et triées par date de mise à jour croissante,
  pages de 100 ; curseur : plus grand `updated_at` vu, à la seconde ; premier passage : la
  transaction la plus récemment mise à jour, rien de signalé ; résumé sans libellé, contrepartie,
  note ni référence). Erreurs propres : `errors[0].code` en `provider_code`.
* **Pennylane** : `me_whoami` (`GET /me` ; compte extérieur = entreprise, libellé : nom commercial,
  sinon raison sociale ; jamais l'utilisateur) et `changelog_changes` (journal des changements
  d'une des 11 ressources depuis `start_date`, pages de 1 000 par `cursor`, en-tête `X-Company-Id`
  facultatif ; curseur : plus grand `processed_at` vu, à la seconde ; premier passage : dernière
  minute, rien de signalé ; curseur hors des 4 semaines conservées (`422`) :
  `CONNECT_POLL_CURSOR_INVALID`, repris neuf).
* **Shopify** : `shop_whoami` (requête `shop { id name myshopifyDomain }` ; compte extérieur =
  identifiant global de la boutique, libellé : nom, sinon domaine ; jamais le propriétaire).
  Style `graphql_errors` des opérations déclarées : `ACCESS_DENIED` de Shopify lu comme portée
  manquante (`CONNECT_SCOPE_MISSING`).

Générateur (`scripts/connect/generate.py`), changements de la PR B3, tous essayés par
`scripts/connect/tests/` :

* `[graphql] skip_connections` : connexions imbriquées non sélectionnées (Shopify exige `first`
  ou `last` sur chacune ; chacune se lit par sa propre requête) ; `[graphql] page_size` : valeur
  par défaut de `first` des connexions de premier niveau ;
* `[[services.pattern]]` : service choisi par expression régulière sur la clé de l'opération
  (`query products`, `mutation productCreate`), pour un schéma GraphQL sans étiquette ;
* `[inputs] headers_omitted` : en-têtes jamais repris comme entrées (jeton du bac à sable,
  session d'authentification forte de Qonto) ; `[inputs] integers` : paramètres de requête
  déclarés en texte lus comme entiers (`page`, `per_page` de Qonto) ;
* `scopes_any` : portées d'une même exigence données comme des alternatives (Pennylane :
  `x:readonly` ou `x:all`) ;
* `[cases] config` : configuration de la connexion des cas (étiquette d'adresse `shop`) ;
* exemple d'un paramètre contraire à son propre schéma (type, énumération) écarté du cas, noté ;
* format `uuid`, `date` ou `date-time` contredit par l'exemple de la spécification (IBAN de Qonto déclaré en `uuid`, période « 01-2023 » en `date`)
  écarté, règle déduite du nom ou de la longueur, noté ;
* énumération écrite en `oneOf` de `const` (codes de refus AFNOR, statuts des factures
  fournisseurs de Qonto) lue comme une règle `enum` ;
* motifs de jetons ajoutés : `whsec_` (secret de signature), `ory_at_`, `ory_rt_` (Qonto),
  `shpat_`, `shpca_`, `shppa_`, `shpss_` (Shopify), `AKIA` (identifiant de clé d'accès AWS d'une adresse présignée) ; mêmes motifs refusés dans les cas par
  `tests/it/execute.rs`.

Abonnements chez le fournisseur (`src/subscriptions.rs`), forme vérifiée sur les spécifications :
`qonto_webhook_subscription` **corrigé** (chemin par défaut `v2/webhook_subscriptions`, l'adresse
de base de Qonto étant à la racine de l'hôte ; corps `{ callback_url, types }`, secret rendu une
fois), `pennylane_webhook_subscription` **confirmé** (`webhook_subscriptions`, corps
`{ callback_url, events }`, réponse `201` `{ id, secret }`), `shopify_webhook_subscription`
**corrigé** (adresse dans `uri` : `callbackUrl` est déprécié en `2026-10`).

Libellés `lyxal_i18n` (`seeds/connect_i18n.surql`) : nom, description et déclencheurs des trois
connecteurs, catégories `banking`, `accounting` et `ecommerce`.

## Décisions prises en PR B3, absentes du plan (validées par le CTO le 2026-12-06, délégation)

| Point | Décision |
| :--- | :--- |
| Licences des spécifications | Aucune des trois ne déclare de licence (conditions d'utilisation des fournisseurs seulement) : **non recopiées**. Qonto : pas de `[source] download` (aucune adresse unique ; répertoire de 215 blocs extraits des pages de la référence, empreinte du répertoire notée) ; Pennylane : `[source] download` ; Shopify : schéma d'introspection sans adresse de téléchargement anonyme, régénération par `--spec` |
| Modifications des exemples | Qonto : secret de signature `whsec_…` de l'exemple de création d'un abonnement de webhook (deux occurrences) remplacé par `jeton-exemple` dans les cas ; adresse présignée d'une pièce jointe (identifiant de clé d'accès AWS `AKIA…`, deux occurrences, lecture d'une transaction) remplacée par `jeton-exemple` (motif `AKIA` ajouté au générateur et à la recherche des cas) ; IBAN des exemples de virement à clé de contrôle fausse (trois opérations) remplacés par des IBAN d'essai valides (`[cases.input]`) ; l'entrée `secret` du cas fixée à une valeur fictive de 32 caractères par `[cases.input]` (`jeton-exemple` est plus court que le minimum du schéma) |
| Qonto : spécification | Aucune description OpenAPI complète publiée : blocs OpenAPI 3.1.1 de chaque page de la référence Business API réunis par `merge_openapi` (17 pages d'événements de webhook sans chemin) ; périmètre Onboarding API exclu (réservée aux partenaires) |
| Qonto : adresses et moyens | Adresse de base à la racine de `thirdparty.qonto.com` (version dans le chemin) ; adresse de jeton OAuth écrite d'après le guide (la description ne donne que `refreshUrl`) ; clé d'API en `composite_key` (`identifiant:clé secrète`, ni Basic ni Bearer) |
| Qonto : authentification forte | Sessions SCA et sessions simulées du bac à sable exclues, en-têtes SCA et jeton du bac à sable jamais repris comme entrées : une écriture soumise à l'authentification forte est refusée par Qonto tant que la personne ne l'a pas validée dans l'application Qonto ; aucune validation par le connecteur |
| Qonto : écritures sensibles | Virements, cartes et suppressions marqués sensibles (`coverage.md`) et soumis aux portées distinctes déclarées par Qonto (`payment.write`, `card.write`…) ; la désactivation par organisation (plan §15 point 10) **n'existe pas** dans `lyxal_connect` : non faite, à reprendre |
| Qonto : lectures par `POST` | Effet `read` imposé : exigences des bénéficiaires et virements internationaux, validation d'une facture récurrente, vérification du bénéficiaire (simple et groupée), preuve d'un virement, recherche des fournisseurs |
| Qonto : téléversements | Pièces jointes et imports de factures en `multipart/form-data` exclus (à écrire à la main avec l'encodeur `multipart_form_data`) ; lecture d'une organisation par `slug` (v1 et v2) exclue (doublon de `organization_whoami`) |
| Qonto : interrogation | `bank_account_id` obligatoire (Qonto filtre les transactions par compte) ; un abonnement par compte |
| Qonto : règle manquante du Core | UUID en texte (la règle `uuid` n'accepte qu'un UUID natif) : remplacé par une expression régulière, signalé |
| Pennylane : OAuth | Adresse de jeton `https://app.pennylane.com/oauth/token` d'après le guide (la description déclare `/oauth/oauth/token`) ; portée des abonnements de webhook `companies:webhook_subscriptions:all` d'après le guide (absente de la description) ; portées `x:readonly` ou `x:all` d'une même exigence lues comme alternatives (`scopes_any`) : seules les portées communes sont exigées, les autres offertes à l'autorisation |
| Pennylane : interrogation | `changelog_changes` par `start_date` (4 semaines d'historique) : curseur plus ancien refusé par Pennylane (`422`) lu comme curseur périmé ; en-tête `X-Company-Id` en entrée (jeton de cabinet) ; déclencheur de liste proposé par le générateur (`customer_invoice_list`) non retenu |
| Pennylane : téléversements | 7 opérations `multipart/form-data` exclues (pièces jointes, imports de factures électroniques, annexes) |
| Shopify : périmètre | Toutes les requêtes et mutations non dépréciées de la racine (756 générées, sous les 3 000 opérations d'un paquet) en 42 services choisis par motif du nom (64 au plus) ; 74 champs dépréciés exclus ; mutations qui rendent un secret exclues : jeton délégué, jeton de vitrine, adresse d'activation d'un compte client, adresse de mise à jour d'un moyen de paiement, données de duplication d'un moyen de paiement |
| Shopify : documents GraphQL | Champs scalaires et identifiants des objets liés à profondeur 2 ; connexions imbriquées non sélectionnées (`skip_connections`, 172 types : chacune multiplie le coût et exige `first`) ; `first = 50` par défaut ; unions non développées (fragments à écrire à la main) |
| Shopify : portées | Le schéma ne déclare aucune portée par champ : aucune opération ne déclare de portée (aucun contrôle local) ; portées offertes à l'autorisation écrites à la main d'après la liste des portées d'accès de Shopify ; refus de Shopify (`ACCESS_DENIED`) rendu en `CONNECT_SCOPE_MISSING` ; écritures sensibles marquées mais **sans portée distincte déclarée** : non fait, à reprendre (table des portées par service) |
| Shopify : jeton OAuth | Jeton OAuth posé dans l'en-tête `X-Shopify-Access-Token` (`apply: "api_key_header"` d'un moyen `oauth2_code`) au lieu de `Authorization: Bearer` : en-tête documenté de l'API d'administration ; aucune adresse de révocation (l'accès se retire en désinstallant l'application) |
| Shopify : webhooks | Secret de l'application saisi (`supplied`) ; sujet choisi par la configuration du point (234 sujets) ; webhooks RGPD obligatoires d'une application publique (`customers/data_request`, `customers/redact`, `shop/redact`, déclarés dans la configuration de l'application, sans API) **non faits** : routage d'un webhook d'application vers la connexion de sa boutique absent |
| Shopify : opérations en masse | Résultat JSONL (adresse rendue par `bulk_operation_get`) non téléchargé par le connecteur (flux vers `lyxal_storage` reporté, plan §15 point 11) |
| Services | Libellés français des 1 122 opérations générées écrits un à un (`[labels_fr]`, glossaire `scripts/connect/glossaire.toml`) ; noms stables renommés quand le nom dérivé était trompeur (22 pour Pennylane, 3 pour Shopify) |
| Versions | Trois connecteurs en `0.1.0` (régime pré-production : première version publiée) |

## Connecteurs du lot B, PR B2 : HubSpot, Brevo, WhatsApp Business

Trois connecteurs **générés** par `scripts/connect/generate.py` (services complets), relus (points
de `coverage.md` cochés après relecture), complétés par quelques opérations écrites à la main
(`keep` de `generate.toml`, fonctions `connectors/<id>/functions/<id>.surql`), enregistrés au
catalogue par la release (`HUBSPOT`, `BREVO`, `WHATSAPP` dans `RELEASE_CONNECTORS`). Un cas
enregistré par opération (et un `404` et un `429` par service), rejoué par `tests/it/execute.rs` ;
fonctions propres jouées par `tests/connectors/<id>.test.surql`.

| Connecteur | Spécification (licence) | Opérations | Moyens | Déclencheurs |
| :--- | :--- | :--- | :--- | :--- |
| `hubspot` | 107 descriptions OpenAPI du catalogue `api.hubspot.com/public/api/spec/v1/specs` (version `LATEST` non bêta de chaque API ; aucune licence déclarée : **non recopiées**, `[source] download` et empreinte `sha256:9e1b3ab8…` du répertoire notée dans `coverage.md`) | 1 035 (1 033 générées, 2 à la main), 56 services ; 151 exclues avec leur raison | OAuth 2.0 de l'application publique (client en `client_secret_post`, sans PKCE), jeton d'application privée (Bearer) ; style d'erreur `hubspot` | interrogation `crm_objects` (`crm_object_changes`, recherche sur la date de dernière modification) |
| `brevo` | OpenAPI 3.0 `swagger_definition_v3` 3.0.0 (MIT déclarée par la description, recopiée dans `specs/brevo/`) | 310 (306 générées, 4 à la main), 37 services ; 7 exclues (et 2 remplacées par une opération écrite à la main) | Clé d'API (en-tête `api-key`) ; erreur au pointeur `/code` | `transactional_events`, `marketing_events` (abonnement `brevo_webhook`, jeton porteur vérifié par `shared_token`) ; interrogation `email_events` (`email_event_changes`) |
| `whatsapp` | OpenAPI 3.1 `business-messaging-api_v23.0` de `facebook/openapi` (MIT du dépôt, recopiée dans `specs/whatsapp/` avec `LICENSE`) | 84 (76 générées, 8 à la main), 13 services ; 30 exclues (et 8 remplacées par une opération écrite à la main) | Jeton d'utilisateur système (Bearer) ; style d'erreur `meta` ; version `v23.0` fixée dans le chemin (`[paths.fixed]`) | `events` (webhook saisi, poignée de main `meta_hub_challenge`, `X-Hub-Signature-256`, éléments `entry[]`) |

Opérations écrites à la main :

* **HubSpot** : `account_whoami` (compte extérieur = portail, libellé « HubSpot <portalId> », ni
  nom ni adresse) et `crm_object_changes` (recherche `POST /crm/objects/2026-09/{type}/search`
  filtrée sur `lastmodifieddate` des contacts ou `hs_lastmodifieddate` des autres objets, en
  millisecondes, triée par date croissante, pages de 100 par `after` ; curseur : plus grand
  `updatedAt` vu, à la milliseconde ; premier passage : l'objet le plus récent, rien de signalé ;
  résumé sans propriété : type, identifiant, dates, archivé). Style d'erreur `hubspot` ajouté aux
  opérations déclarées (`category` en `provider_code` ; `RATE_LIMITS` débit, `MISSING_SCOPES`
  portée manquante).
* **Brevo** : `account_whoami` (compte extérieur = organisation, libellé : nom de l'entreprise,
  jamais l'adresse de connexion), `crm_file_upload` (`multipart/form-data`, 4 Mio au plus),
  `email_event_changes` (événements des courriels transactionnels, filtrés au jour par Brevo :
  fenêtre `days` du jour du curseur et de la veille, pages de 500 par `offset`, curseur à la
  seconde ; résumé sans adresse, sans IP ni lien), `conversation_visitor_group_update` (`groupId`
  sans type dans la spécification : texte ou `null`).
* **WhatsApp Business** : `me_whoami` (`GET /me`, utilisateur du jeton), `media_upload`,
  `flow_create`, `flow_update`, `flow_migrate`, `flow_asset_update`,
  `business_encryption_key_set` (corps `multipart/form-data` par l'encodeur
  `multipart_form_data`, 4 Mio au plus), `business_account_assigned_user_add` (liste des tâches : corps JSON, accepté
  par la Graph API, au lieu du formulaire de la description, dont les champs déclarés ne portent
  que du texte). Style d'erreur `meta` ajouté aux opérations déclarées (`error.code` en
  `provider_code` ; codes de débit 4, 17, 32, 613, 80007, 130429, 131048, 131056 ; jeton refusé
  190 ; permission manquante 10 et 200 à 299).

Générateur (`scripts/connect/generate.py`), changements de la PR B2, tous essayés par
`scripts/connect/tests/` :

* API décrite en **plusieurs fichiers** (HubSpot : une description par API) : répertoire de
  descriptions OpenAPI réunies par `merge_openapi` (composants préfixés par le nom du fichier,
  portées réunies, doublons notés, une seule adresse exigée) ; `[services.files]` : service choisi
  par le fichier source ;
* segments de version datés (`2026-09`, `2027-03-beta`) écartés des noms dérivés ;
* `[paths.fixed]` : paramètre de chemin fixé à un segment littéral (`{Version}` de Meta), jamais
  une entrée ;
* exigences de sécurité alternatives : seules les portées communes sont exigées ;
* identifiant d'un numéro chez le fournisseur (`phone_number_id`) qui n'est pas un numéro ; règle
  `phone` du nom écartée quand la spécification déclare un motif (numéro sans « + » de Meta) ;
  code de devise ou de pays écarté quand l'exemple le contredit ;
* motifs de jetons ajoutés : `xkeysib-`, `xsmtpsib-` (Brevo), `pat-na1-`, `pat-eu1-` (HubSpot),
  valeurs commençant par `EAA` (Meta) ; mêmes motifs refusés dans les cas par `tests/it/execute.rs`.

Libellés `lyxal_i18n` (`seeds/connect_i18n.surql`) : nom, description et déclencheurs des trois
connecteurs, catégories `marketing` et `crm`.

## Décisions prises en PR B2, absentes du plan (validées par le CTO le 2026-12-06, délégation)

| Point | Décision |
| :--- | :--- |
| Licences des spécifications | Brevo (MIT déclarée par la description) et WhatsApp (MIT du dépôt `facebook/openapi` ; `info.license` nomme les « Meta Platform Terms », conditions d'usage de l'API) recopiées ; HubSpot (aucune licence déclarée) **non recopiée** : `[source] download`, empreinte du répertoire des 107 descriptions notée, régénération par `--spec` ; `check_connectors.py` signale « génération non rejouée » pour HubSpot |
| Modifications des spécifications recopiées | Chaînes à l'allure de clés remplacées par `jeton-exemple` (protection des envois) : Brevo, clé de sous-compte `xkeysib-…` (2) et clé de suivi `marketingAutomation.key` (2) ; WhatsApp, jeton `EAA…` (1) et exemples `eyJ…` (13). WhatsApp : motif E.164 du dossier de conformité échappé deux fois par Meta (refusait tout numéro, 8 occurrences) corrigé. Chaque modification est notée dans `generate.toml` (`[source] license`) et `coverage.md` |
| HubSpot : périmètre | 107 API (version `LATEST` non bêta), 1 184 opérations lues au lieu des 1 454 du plan : API du groupe « Test », préversions sans version stable et bêtas écartées ; 136 opérations sans moyen OAuth exclues (clé de développeur `developer_hapikey`, OAuth lui-même, séquences et journal des webhooks déclarés `security: []`, à confirmer) ; opérations `multipart/form-data` (fichiers, imports, HubDB, code source, Data Studio) exclues automatiquement, reportées |
| HubSpot : secrets dans une réponse | Création et réinitialisation d'un jeton SMTP exclues (la réponse rend le mot de passe SMTP) ; un jeton se lit sans mot de passe |
| HubSpot : services | 56 services : un paquet en porte 64 au plus (`ConnectorPackage`) ; objets du commerce (produits, devis, commandes, paniers, factures, paiements, abonnements, taxes, liens de paiement, catalogues de prix), activités (appels, courriels, réunions, notes, tâches, communications, courrier), partenaires, site web et blog regroupés ; chemins génériques (`/crm/objects/2026-09/{objectType}`) dans `objects` et `associations` |
| HubSpot : OAuth | Sans PKCE (non documenté par HubSpot), client en `client_secret_post` ; point de jeton `/oauth/2026-09/token` et révocation `/oauth/2026-09/token/revoke` depuis le lot F5 (la version 1 est retirée le 16 février 2027) ; portées par défaut : `oauth` et lecture des contacts, entreprises et transactions |
| HubSpot : webhooks | Webhook d'application `events` depuis le lot F5 (`X-HubSpot-Signature-v3`, tableau à la racine, routage par `portalId`) ; l'interrogation `crm_objects` couvre la détection des changements |
| HubSpot : interrogation | Recherche filtrée sur la date de dernière modification (`GTE`, millisecondes) : un objet modifié pendant la passe peut être revu, écarté par la clé `id|updatedAt` ; la recherche de HubSpot rend 10 000 résultats au plus par requête (au-delà : 400) : la page qui dépasserait ce plafond n'est jamais demandée, la passe s'arrête avec le curseur au plus grand `updatedAt` vu et la suivante repart de cette date (`GTE` : objets de même date relus, déjà vus écartés par leur clé) ; plus de 10 000 objets modifiés à la même milliseconde ne font pas avancer le curseur (limite connue) ; un type d'objet par abonnement (objets standard ou `2-<n>`) |
| HubSpot : libellés | Libellés français composés à partir d'un glossaire écrit à la main (objets du CRM, CMS, marketing) et de formules d'actions communes (≈ 630), les autres écrits un à un (≈ 400) |
| Brevo : périmètre | 315 opérations lues au lieu des 292 du plan (spécification plus récente) ; partenaire (`partner-key`) non offert ; import d'entreprises et d'affaires en CSV reporté ; SSO et clé de sous-compte exclus (secrets dans la réponse) ; `GET /crm/pipeline/details` dépréciée exclue |
| Brevo : interrogation | `email_event_changes` filtrée au jour par Brevo (`days`, 90 au plus) : fenêtre du jour du curseur et de la veille ; suggestions d'interrogation des contacts et entreprises du générateur non retenues ; type de webhook `inbound` non offert |
| Brevo : entrée sans type | `groupId` de `PUT /conversations/visitorGroup` sans type dans la spécification : la règle générée d'une valeur sans type (`max_serialized_length`) refuse un texte ; opération écrite à la main (texte ou `null`). Les autres entrées sans type des connecteurs générés gardent cette règle (objet ou liste) : signalé, à reprendre dans le générateur |
| Brevo : exemples des cas | Exemples des privilèges d'un utilisateur imbriqués dans une liste et permissions hors énumération (`my_looks`, `explore_create`), numéros `+91xxxxxxxxxx` des événements qui ne sont pas au format E.164 : corrigés dans `[cases.input]` (numéros fictifs) |
| WhatsApp : moyens | Jeton d'utilisateur système saisi (§15 point 9) ; inscription intégrée et opérations des fournisseurs de solutions (solutions multi-partenaires, numéros pré-vérifiés, « au nom de ») exclues ; jeton de l'application jamais par une connexion |
| WhatsApp : webhook | `webhook_manual` par connexion (secret de l'application saisi, `meta_hub_challenge`, `X-Hub-Signature-256`) au lieu d'un webhook d'application routé par identifiant du compte WhatsApp Business : routage par compte absent, à reprendre avec l'inscription intégrée |
| WhatsApp : médias | Téléchargement d'un média par son adresse temporaire (`lookaside.fbsbx.com`, autre hôte) reporté ; envoi `multipart/form-data` de 4 Mio au plus |
| WhatsApp : attribution d'un utilisateur | `business_account_assigned_user_add` envoyée en corps JSON (la description la déclare en formulaire avec une liste de tâches, que le formulaire déclaré ne porte pas) : forme JSON de la Graph API, à confirmer sur un compte réel |
| WhatsApp : exemples des cas | Exemples contraires à leur schéma (membres obligatoires absents, identifiant en nombre, code QR hors de son motif, membre `flow_json` inconnu) corrigés dans `[cases.input]` |
| WhatsApp : en-tête `User-Agent` | Paramètre d'en-tête facultatif de la spécification gardé en entrée (`user_agent`, contrôlé par le motif de la spécification) |
| Générateur | Descriptions en plusieurs fichiers, `[services.files]`, versions datées, `[paths.fixed]`, portées communes des exigences alternatives, `phone_number_id`, motif déclaré qui prévaut sur la règle `phone`, devise et pays contredits par l'exemple, motifs de jetons de Brevo, HubSpot et Meta (section précédente) |
| Données des cas | Exemples des spécifications ; cas écrits à la main sur données fictives ; aucun jeton réel (motifs `xkeysib-`, `xsmtpsib-`, `pat-na1-`, `pat-eu1-`, `"EAA` ajoutés au contrôle des cas) |
| Lectures par `POST` (après relecture, validé par le CTO le 2026-12-06, délégation) | Effet `read` imposé par `[effects]` : HubSpot, 89 recherches (`*_search`), lectures par lot (`*_batch_read`, désabonnements lus), traduction d'identifiants de listes (`crm_list_idmapping_create`) et contrôle d'un catalogue de prix (`price_book_validate`) ; Brevo, aperçu d'un gabarit (`smtp_template_preview`) et contrôle d'un parcours d'automatisation (`automation_workflow_validate`). Reprises sur `5xx` et panne réseau, jamais d'issue inconnue d'écriture. Réponse rendue entière (`[output.operations]` vide : total et `paging` des recherches, `status` et `errors` des lectures par lot, aperçu complet). Gardées en écriture : suggestion de charte de Brevo (quota de recherches à ne pas rejouer), exports (travail lancé, courriel envoyé). WhatsApp : aucune lecture par `POST`. Versions `0.1.1` de `hubspot` et `brevo` |
| Portées offertes à l'autorisation (après relecture, validé par le CTO le 2026-12-06, délégation) | Une opération à exigences alternatives n'exige que leurs portées communes ; les autres portées de ces exigences, exigées par aucune opération, sont écrites par le générateur dans `offered_scopes` du moyen OAuth (`connector.json`, 500 au plus) et acceptées par `fn::connect_oauth_begin` et la création d'une connexion de compte de service, en plus de `default_scopes` et des portées des opérations. HubSpot : 203 portées offertes (dont `crm.objects.contacts.write`, `crm.objects.deals.write`, `crm.objects.tickets.read`), demandables en OAuth. Aucun autre connecteur n'a d'exigence alternative |

## Connecteurs du lot B, PR B1 : GitHub, Notion, Dropbox

Trois connecteurs **générés** par `scripts/connect/generate.py` (services complets), relus (points
de `coverage.md` cochés après relecture), complétés par quelques opérations écrites à la main
(`keep` de `generate.toml`, fonctions `connectors/<id>/functions/<id>.surql`), enregistrés au
catalogue par la release (`GITHUB`, `NOTION`, `DROPBOX` dans `RELEASE_CONNECTORS`). Un cas
enregistré par opération (et un `404` et un `429` par service), rejoué par `tests/it/execute.rs` ;
fonctions propres jouées par `tests/connectors/<id>.test.surql`.

| Connecteur | Spécification (licence) | Opérations | Moyens | Déclencheurs |
| :--- | :--- | :--- | :--- | :--- |
| `github` | OpenAPI 3.0 de `github/rest-api-description`, `api.github.com` 1.1.4 (MIT, recopiée dans `specs/github/` avec sa licence) | 1 196 (1 191 générées, 5 à la main), 44 services ; 97 exclues avec leur raison (dont `GET /feeds`, dont les adresses privées portent un jeton) | OAuth 2.0 (PKCE S256), installation d'application GitHub (`github_app_installation`), jeton personnel (Bearer) ; en-têtes `X-GitHub-Api-Version: 2022-11-28` et `Accept: application/vnd.github+json` | `repo_events`, `org_events` (abonnement `github_hook`, `X-Hub-Signature-256`) ; interrogation `notifications` (`notification_changes`) et `repo_events_polled` (`repo_event_changes`) |
| `notion` | OpenAPI 3.1 de `developers.notion.com/openapi.json` (aucune licence déclarée : **non recopiée**, `[source] download` et empreinte `sha256:480cbe57…` notée dans `coverage.md`) | 65 (60 générées, 5 à la main), 15 services ; 8 exclues | Jeton d'intégration (Bearer), OAuth 2.0 de l'intégration publique (client en Basic, `owner=user`) ; en-tête `Notion-Version` | `events` (webhook saisi, jeton reçu par la poignée de main `notion_verification_token`, `X-Notion-Signature`) ; interrogation `pages` (`page_changes`) et `entries` (`data_source_changes`) |
| `dropbox` | Stone de `dropbox/dropbox-api-spec`, commit `505b07fc` (MIT, recopiée dans `specs/dropbox/` avec sa licence) | 196 (191 générées, 5 à la main), 11 services ; 93 exclues (dont les routes dépréciées et en aperçu) | OAuth 2.0 avec PKCE S256 et accès hors ligne (`token_access_type=offline`), jeton (Bearer) | `changes` (webhook saisi, poignée de main `dropbox_challenge`, `X-Dropbox-Signature`) ; interrogation `files` (`files_changes`, curseur de `files/list_folder`) |

Opérations écrites à la main :

* **GitHub** : `user_whoami` et `installation_whoami` (« qui suis-je » d'un utilisateur et d'une
  installation), `repo_content_get` (chemin découpé en segments ; la spécification déclare à tort
  un corps sur `GET`), `notification_changes` et `repo_event_changes` (pages par l'en-tête `Link` ;
  curseur : plus grand `updated_at` vu, plus grand identifiant d'événement vu). Style d'erreur
  `github` ajouté aux opérations déclarées (`fn::connect_declared_response`, `ERROR_STYLES`) :
  débit lu dans `x-ratelimit-*` et `retry-after` sur `403` / `429`, code de GitHub en
  `provider_code`.
* **Notion** : `workspace_whoami` (compte extérieur = espace de travail), `file_upload_send` et
  `skill_upload` (corps `multipart/form-data` par l'encodeur `multipart_form_data`, 4 Mio au plus),
  `page_changes` (recherche triée par `last_edited_time`) et `data_source_changes` (requête filtrée
  `on_or_after`).
* **Dropbox** : `account_whoami`, `files_upload`, `files_download`, `files_get_thumbnail` (hôte de
  contenu `content.dropboxapi.com`, arguments dans l'en-tête `Dropbox-API-Arg` par `json_headers`,
  contenu binaire de 4 Mio au plus, métadonnées rendues en texte JSON `metadata_json`),
  `files_changes` (curseur de `files/list_folder/get_latest_cursor` puis `…/continue`, curseur
  refusé `reset` en `CONNECT_POLL_CURSOR_INVALID`).

Générateur (`scripts/connect/generate.py`), changements de la PR B1, tous essayés par
`scripts/connect/tests/` :

* `[headers]` : en-têtes littéraux ajoutés à chaque opération (version de l'API, type accepté) ;
* `[effects]` : effet imposé à une opération (lecture par `POST`) ;
* `[cases.input.<opération>]` : entrées d'un cas fixées quand l'exemple de la spécification
  contredit son propre schéma (noté dans `coverage.md`) ;
* `[connector] host_suffixes` : suffixes d'hôtes déclarés (hôte de contenu de Dropbox) ;
* unions `oneOf` / `anyOf` de formes mêlées dont un scalaire contrôlées par `allowed_types` (types
  admis) au lieu de la seule taille sérialisée, qui refusait tout scalaire ;
* exemples de la spécification à l'allure de vrais jetons (`ghp_`, `github_pat_`, `ntn_`…)
  remplacés par `jeton-exemple` dans les cas enregistrés ; membres obligatoires écrits au-delà de
  la profondeur 4 (étiquette `.tag` des unions Stone imbriquées) ; valeur d'une adresse de courriel
  à motif (`client@exemple.test`) ; entrée d'exemple de premier niveau à `null` omise du cas (une
  liaison absente ou nulle n'est pas envoyée par les opérations déclarées) ;
* Stone : exemples en liste et types définis sur place sous un membre (`<Structure>_<Type>`).

Libellés `lyxal_i18n` (`seeds/connect_i18n.surql`) : nom, description et déclencheurs des trois
connecteurs, catégorie `productivity`.

## Décisions prises en PR B1, absentes du plan (validées par le CTO le 2026-12-06)

| Point | Décision |
| :--- | :--- |
| Licences des spécifications | GitHub et Dropbox (MIT) recopiées avec leur licence dans `specs/` ; Notion (aucune licence, conditions d'utilisation seulement) **non recopiée** : `[source] download`, empreinte notée, régénération par `--spec` ; `check_connectors.py` signale « génération non rejouée » pour Notion |
| GitHub : routes `302` | Neuf routes de téléchargement qui ne rendent qu'une redirection (journaux, archives, `tarball`, `zipball`) exclues : `lyxal_outbound` ne suit aucune redirection et une opération déclarée ne rend pas `Location` |
| GitHub : fichiers joints d'une version | `POST …/releases/{id}/assets` (hôte `uploads.github.com`, corps binaire) reporté, signalé |
| GitHub : opérations de l'application | Routes authentifiées par le JWT de l'application ou en Basic par le client OAuth exclues (jamais par une connexion) ; jeton d'installation demandé par Rust |
| GitHub : chemin d'un contenu | `repo_content_get` écrit à la main (segments), la spécification portant un corps d'exemple sur `GET` |
| GitHub : webhook d'application | Le routage d'un webhook d'application par `installation.id` (plan §7.6) n'est **pas** fait : seuls les abonnements de dépôt et d'organisation (`github_hook`) ; à reprendre avec le routage par compte des webhooks d'application |
| GitHub : interrogation | Notifications (`since`, plus grand `updated_at`) et événements d'un dépôt (plus grand identifiant, 300 au plus sur 90 jours chez GitHub) ; la suggestion d'interrogation des tâches d'agents du générateur n'est pas retenue |
| Notion : téléversement | Envoi en une seule partie (corps de 4 Mio au plus ; les parties de Notion font 5 Mio au moins, l'envoi en plusieurs parties attend le flux vers `lyxal_storage`) ; archive de compétence de 4 Mio au plus |
| Notion : webhook | `webhook_manual` par connexion (jeton de vérification reçu une fois) ; le routage d'un webhook d'intégration publique vers plusieurs espaces de travail n'est pas fait |
| Notion : interrogation | Recherche triée par `last_edited_time`, horodatages arrondis à la minute par Notion et index de recherche à cohérence différée : curseur `>=` et déduplication par clé `id@last_edited_time` |
| Notion : identifiants | Identifiant Notion (UUID avec ou sans tirets) contrôlé par la règle `regex` : primitive du Core manquante (UUID en texte sans tirets), signalée, non ajoutée |
| Notion : version de l'API | `Notion-Version` fixée à la version de la spécification lue ; OAuth sans PKCE (non offert par Notion), client authentifié en Basic |
| Dropbox : hôte de contenu | Première requête par adresse complète (`url`) vers `content.dropboxapi.com`, hôte contrôlé contre les suffixes déclarés (`dropboxapi.com`) comme une page suivante ; documenté dans `CONNECTORS.md` §6.1 |
| Dropbox : téléchargements | `metadata_json` rendu en texte JSON (en-tête `Dropbox-API-Result`) : aucune lecture JSON dans la liste blanche des fonctions de connecteurs ; envoi, téléchargement et vignette de 4 Mio au plus ; sessions de téléversement, `download_zip`, aperçus et routes binaires restantes reportés (raison dans `generate.toml`) |
| Dropbox : webhook | `webhook_manual` par connexion ; le routage d'un message de l'application vers **plusieurs** connexions et le réveil de l'interrogation par le webhook (plan §7.9) ne sont pas faits, signalés ; l'interrogation `files` tourne à son intervalle (5 min) |
| Dropbox : équipes | Routes `team/*` générées pour un jeton d'équipe ; en-têtes `Dropbox-API-Select-User` et `Dropbox-API-Path-Root` non offerts (à faire avec les applications d'équipe) ; `team/namespaces/list` et `…/continue` imposées en lecture (portée `team_data.member`) |
| Dropbox : révocation | Aucune adresse de révocation : `auth/token/revoke` de Dropbox n'est pas une révocation RFC 7009 (`lyxal_outbound`) ; l'opération `auth_token_revoke` reste appelable |
| Dropbox : clé d'une suppression | `deleted:<chemin>` (Dropbox ne donne ni identifiant ni date) : une suppression puis une recréation au même chemin dans la fenêtre de déduplication peut être écartée |
| Dropbox : débit | 5 requêtes par seconde, rafale de 20 (Dropbox ne publie pas de limite fixe) |
| Générateur | `[headers]`, `[effects]`, `[cases.input]`, `host_suffixes`, unions de formes mêlées en `allowed_types`, jetons d'exemple remplacés, membres obligatoires écrits en profondeur, adresse de courriel à motif, exemples en liste et types sur place de Stone (section précédente) ; un exemple de spécification qui contredit son schéma est corrigé dans `[cases.input]`, jamais dans le cas |
| Données des cas | Exemples des spécifications (noms et adresses fictifs des éditeurs, ex. `octocat`) ; cas écrits à la main sur données fictives ; aucun jeton réel (motifs `ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_`, `ntn_` ajoutés au contrôle des cas) |

## Décisions prises en PR G3, absentes du plan (validées par le CTO le 2026-12-05)

| Point | Décision |
| :--- | :--- |
| Référence du suivi | La dernière génération, lue dans `coverage.md` (version et empreinte de la spécification) ; aucun fichier d'état propre au suivi, rien d'écrit dans le dépôt par les deux outils |
| Empreinte | Notée par `generate.py` dans `coverage.md` (ligne « Empreinte de la spécification ») ; SHA-256 du fichier, `CRLF` ramené à `LF` (une extraction Windows ne signale rien) ; répertoire Stone : SHA-256 des lignes triées `<fichier>:<SHA-256>` de ses fichiers `.stone` (ceux que lit le générateur) |
| Adresse de téléchargement | Nouvelle clé `[source] download` (adresse HTTPS du fichier publié), à part de `[source] url` qui reste un texte libre de provenance ; lue seulement par `spec_watch.py --fetch` |
| Téléchargement | Bibliothèque standard de Python ; HTTPS seulement, sans identifiants dans l'adresse ; 30 s et 32 Mio par défaut (`--timeout`, `--max-bytes`) ; 3 redirections au plus, vers le même hôte en HTTPS ; `200` exigé ; aucun téléchargement de répertoire Stone ; l'adresse n'apparaît dans aucun message d'erreur |
| Connecteurs suivis | Les connecteurs **générés** (`generate.toml`) ; le plan disait « publiés » : un connecteur écrit à la main n'a pas de spécification déclarée |
| Changement signalé | Empreinte ou version différente, ou empreinte non notée (sortie 1) ; génération rejouée en mémoire pour les écarts ; une spécification absente du poste est « indisponible » (sortie 0), une erreur sort en 2 |
| Anomalies du tableau de bord | Sortie 1 quand un connecteur généré a un rapport absent, illisible ou différent du paquet, une empreinte non notée ou une opération sans cas ; le tableau n'est pas un contrôle de la CI (`check_connectors.py` garde ses règles), seuls ses essais y tournent |

## Décisions prises en PR G2, absentes du plan (validées par le CTO le 2026-12-05)

| Point | Décision |
| :--- | :--- |
| Forme commune | Chaque entrée est ramenée à une description OpenAPI 3 portant des extensions `x-lyxal-*` (clé et chemin de l'opération, effet, corps GraphQL, pagination, style d'erreur, exclusion, origine des noms, points à relire) ; un seul générateur écrit ensuite paquet, cas et rapport, comme en G1 |
| Clé d'une opération GraphQL | `query <champ>` ou `mutation <champ>` (toutes les opérations partagent `POST /graphql`) : clé de `[names]` et de `[exclude]`, colonne « Méthode et chemin » du rapport |
| Adresse GraphQL | `[connector] base_url` et `[graphql] path` (défaut `graphql`) ; titre et version notés de `[graphql] title` et `version` (un schéma n'en porte pas) |
| Noms GraphQL | Requête qui rend une liste ou une connexion : `<champ au singulier>_list` ; autre requête : `<champ>_get` ; mutation : `<champ>` en `snake_case` (`customerCreate` → `customer_create`) |
| Document minimal | « Profondeur 2 » lue ainsi : champs scalaires et énumérations du résultat ; objets du premier niveau développés à leurs scalaires ; au-delà, `{ id }` seul quand l'objet a un `id` ; champs dépréciés et champs à argument obligatoire omis ; unions non développées (`__typename`, signalées) ; connexion : `nodes` (sinon `edges`) et `pageInfo` |
| Entrées GraphQL | Une entrée par argument du champ racine (nom en `snake_case`, variable à son nom GraphQL) ; objets d'entrée validés par un schéma d'objet (4 niveaux, comme G1) ; `Int` borné à 32 bits ; scalaires personnalisés reconnus par leur nom (`DateTime`, `Date`, `URL`, `Email`, `UUID`…), les autres en taille sérialisée bornée (signalés) ; argument `after` d'une connexion retiré des entrées (porté par la page) ; variables absentes omises |
| Sortie GraphQL | Connexion : ses éléments ; mutation : l'objet rendu quand il est seul hors de `userErrors`, sinon tout le résultat ; autre requête : le champ |
| Erreurs GraphQL | `graphql_errors`, avec `user_errors` quand le résultat d'une mutation a `userErrors` ; abonnements (`subscription`) exclus automatiquement (décision L44) |
| Cas GraphQL | Réponse d'exemple construite depuis la sélection (un élément par liste, `userErrors` vide), non par la synthèse générique bornée à 4 niveaux |
| Noms Discovery | Tirés de l'identifiant de la méthode (ressources au singulier puis méthode : `calendars.events.list` → `calendar_event_list`) plutôt que du chemin ; service = première ressource |
| Chemins Discovery | `{+nom}` (expansion réservée) remplacé par `flatPath` et ses paramètres de chemin (signalé), opération exclue sans `flatPath` ; paramètres communs de Google (`fields`, `alt`…) non repris ; envoi et téléchargement de fichiers (`mediaUpload`) non repris, métadonnées seulement (signalé) |
| Types Discovery | `int64`, `uint64`, `google-duration` en texte contrôlé par `regex` ; `google-datetime` en date ISO 8601 ; bornes écrites en texte converties ; erreurs `google` par défaut ; version de la spécification = `revision` |
| Authentification Discovery et Stone | Les documents ne donnent pas les adresses d'autorisation ni de jeton : moyens écrits dans `[auth] entries` (signalé) ; portées reprises par opération |
| Routes Stone | `POST /<espace>/<route>[_v<n>]` sous `[connector] base_url` (exigée : Stone ne donne pas l'hôte) ; noms `<espace>_<route>[_v<n>]` ; service = espace de noms ; effet `read` pour une portée en `.read`, sinon `write` ; routes `download` / `upload` ou d'un autre hôte que `api` (en-tête `Dropbox-API-Arg`, contenu binaire) et routes `is_preview` exclues ; `auth = "noauth"` sans authentification, comptes d'équipe et d'application signalés |
| Types Stone | Union sans valeur : énumération de textes (forme courte acceptée par le service) ; union à valeur : objet à `.tag` ; sous-types énumérés lus par les champs du type de base (signalé) ; motif ancré `^(?:…)$` ; `UInt64` sans borne haute ; exemple `default` des arguments repris par les cas ; erreurs `json_pointer` sur `/error/.tag` ; suite `<route>/continue` en pagination `continue_operation` quand le résultat a `cursor` et `has_more` |
| Généralisations | Essai par défaut : première lecture sans entrée obligatoire (et non première `GET`) ; écritures sensibles : aussi les routes Stone et mutations nommées `delete`, `remove`, `destroy`, `purge` ; valeur d'exemple d'un texte à motif choisie conforme au motif (`/exemple`, `id:exemple`, `1`…) quand `exemple` ne l'est pas |
| Preuve | Connecteurs d'essai `test_graphql`, `test_discovery`, `test_stone` écrits depuis des descriptions rédigées pour les essais (hôtes `*.lyxal.test`) ; aucun connecteur réel généré (Dropbox, Shopify… : lot B) |

## Décisions prises en PR G1, absentes du plan (validées par le CTO le 2026-12-05)

* **Versions en pré-production** : le plan (§6.1) parle de version majeure ou mineure ; en
  `0.y.z` (`AGENTS.md` §0.3), une rupture donne `0.(y+1).0` et un ajout `0.y.(z+1)`.
* **Fichiers de génération hors du paquet** : `generate.toml` et `coverage.md` vivent dans
  `connectors/<id>/` mais ne sont ni embarqués, ni comptés dans l'empreinte, et refusés à la
  publication à chaud.
* **UUID en texte** : la règle `uuid` du Core n'accepte qu'un UUID natif ; le format `uuid` d'une
  spécification passe par `regex` et le manque est signalé dans le rapport (besoin du Core, non
  ajouté).
* **Déclencheurs par interrogation proposés, non générés** : ils exigent une fonction de réponse
  propre (`{ items, cursor }`) ; le rapport les propose à relire. Les cas « première passe » et
  « nouveauté » exigés par le plan (§6.2) attendent donc les déclencheurs écrits.
* **Cas d'erreur** nommés `<opération>.<statut>.json` ; champ `requests` des cas (réponse servie
  autant de fois : le `429` est repris trois fois par le transport).
* **YAML** : lu par PyYAML en import facultatif (aucune dépendance ajoutée) ; sans lui, une
  description YAML est refusée avec un message et l'essai correspondant est sauté.
* **Couverture des cas exigée par la CI pour les seuls connecteurs générés** (ceux qui ont un
  `generate.toml`) ; les connecteurs écrits à la main gardent la règle actuelle.
* **Libellés français** : écrits dans `[labels_fr]` ; le générateur pose « (à traduire) » suivi
  du libellé anglais, refusé par la CI.

## Décisions prises en PR A7, absentes du plan (validées par le CTO le 2026-12-05)

| Point | Décision |
| :--- | :--- |
| Clé de l'application GitHub | Une clé par connexion (comme un compte de service), saisie avec l'identifiant de l'application ; pas encore d'application GitHub de l'installation partagée par `connect_app` ni de parcours d'installation par redirection (à faire avec le connecteur `github` du lot B) |
| Installation | Étiquette d'adresse `config` du point de jeton (`installation_id`), fixée à la création ; une connexion par installation |
| Droit de création | `connect.connection.manage` seulement : la clé d'une application signe pour toutes ses installations |
| Format de la clé | PKCS#8 ou PKCS#1 (`RsaSigningKey::import_pkcs8`, `import_pkcs1` de `lyxal_crypto`, validé par le CTO le 2026-12-05) : la clé que GitHub fait télécharger (PKCS#1) est acceptée telle quelle ; rangée dans `lyxal_secrets` en PEM PKCS#8 seulement |
| Jeton d'installation | Gardé en mémoire par nœud (comme `client_credentials`), jamais rangé ; aucune révocation (`DELETE /installation/token` non appelé) ; permissions et dépôts du jeton : ceux de l'installation (aucune restriction demandée) |
| Code | `CONNECT_APP_KEY_INVALID` (thème autorisation) pour une clé ou un identifiant d'application refusés |
| Clé composée | Noms des parties seulement remis à SurrealQL (comparés aux parties déclarées par le Core) ; valeurs contrôlées en Rust (en-tête valide) ; toutes les parties rangées ensemble dans `lyxal_secrets` |
| Signature AWS | Région littérale ou étiquette d'adresse (`{region}`), service déclaré par le moyen ; `s3` : empreinte du corps en en-tête et chemin encodé une fois, autres services : chemin encodé deux fois ; corps entier signé (pas de corps en morceaux `STREAMING-…`) ; requête envoyée sous sa forme canonique |
| `apply` | Liste fermée à part dans `Schemes` (`apply`), remise à la base avec les moyens : un moyen n'est plus forcément une façon d'appliquer (`github_app_installation` s'applique en `bearer`) |
| Contrôle des déclarations | Parties, en-têtes, service et région contrôlés par `ConnectorPackage` en Rust (format fermé), points OAuth interdits par `fn::connect_definition_check` |

## Décisions prises en PR A6, absentes du plan (choix prudents, soumis au CTO)

| Point | Décision |
| :--- | :--- |
| Clé des compteurs | `connect_usage:[organisation, jour, connexion, service]` : lecture d'une organisation par plage de clés, ajout par `UPSERT … +=` ; un appel refusé avant la préparation (service inconnu) est rangé sous le service `""` |
| Classes | Refusé = aucune requête partie chez le fournisseur (`OutboundError::is_unsent` de `lyxal_outbound` : nom introuvable et connexion impossible compris, aucun octet compté) ; en échec = une requête est partie (y compris débit et issue inconnue) ; les reprises internes d'un appel ne sont pas comptées à part |
| Octets | Corps de chaque requête partie et de chaque réponse lue, pages comprises ; en-têtes non comptés ; `Body::len` ajouté à `lyxal_outbound` pour cela |
| Essais de connexion | Comptés comme des appels (opération d'essai, « qui suis-je ») |
| Écriture périodique | Worker par nœud (`LyxalWorker`) plutôt qu'une tâche du planificateur : chaque nœud a ses totaux en mémoire, une tâche n'en viderait qu'un ; dernière écriture à l'arrêt propre |
| Lot refusé | Un code métier rendu par `fn::connect_usage_flush` écarte le lot (compté) ; après une erreur de transport, le lot est gardé tel quel (même identifiant, même contenu) et renvoyé |
| Écriture rejouable | Identifiant de lot (UUID v7) tiré par le nœud ; table `connect_usage_batch` inscrite dans la même transaction que les ajouts, lot déjà inscrit rendu `replayed` sans rien ajouter ; lignes gardées 7 jours. Retenu plutôt qu'une écriture de valeurs absolues par nœud (une ligne par nœud et par clé : lecture à sommer, nœuds disparus à garder) ou qu'un journal d'appels (une écriture par appel, exclue par le plan) |
| Dernière écriture | Par le worker à son arrêt, puis par `lyxal-server` après le drainage des requêtes HTTP (`UsageFinalFlush`, `bootstrap.rs`) ; aucun changement de `lyxal_host` ni de l'ordre d'arrêt des modules |
| Bornes de la mémoire | 100 000 totaux en attente, 10 000 séries de mesures, 200 codes de refus avant la préparation |
| Conservation | Réglage `usage_retention_days` de l'installation seulement (30 à 3 650 jours, 400 par défaut) ; jours plus anciens refusés à l'écriture |
| Lecture | Organisation exigée (pas de lecture de toute l'installation) ; période de 400 jours au plus, code `CONNECT_USAGE_RANGE_INVALID` ajouté (thème paramètres) |
| Mesures des webhooks | Section `connect` de `/metrics` : mêmes compteurs que la sonde (`WebhookStats` partagé) |

## Décisions prises en PR A5, absentes du plan (validées par le CTO le 2026-12-03)

| Point | Décision |
| :--- | :--- |
| Courrier Microsoft | Requête delta par dossier (`/me/mailFolders/{dossier}/messages/delta`, `inbox` par défaut, dossiers connus seulement) : Graph v1.0 n'offre pas de `/me/messages/delta` (le plan le nommait) ; à confirmer aux essais réels |
| Agenda Microsoft | Graph v1.0 ne suit les changements d'un agenda que dans une vue bornée (`/me/calendarView/delta?startDateTime=…&endDateTime=…`, fenêtre fixée par la première requête et gardée dans le `deltaLink` ; `/me/events/delta` du plan n'existe qu'en beta). Fenêtre déclarée par le déclencheur : `past_days` (0 à 365, 30 par défaut) et `future_days` (1 à 730, 365 par défaut), bornes vérifiées par `lyxal_core` ; début = minuit UTC d'il y a `past_days` jours. Curseur = « début de la fenêtre `|` `deltaLink` » (le `deltaLink` est opaque). **Glissement** : au premier appel d'une passe, si la fenêtre a 1 jour de retard sur celle du jour et que la réponse n'apporte aucun changement, ou si elle a 7 jours de retard, `CONNECT_POLL_CURSOR_INVALID` → curseur repris neuf (`connect.trigger.cursor_reset`) et premier passage sur la nouvelle fenêtre **sans rien signaler** : signaler toute la fenêtre chaque jour noierait les abonnés, et attendre une passe calme évite de perdre les changements apportés par la réponse (au plus 7 jours de retard sur un agenda jamais calme, où les changements de la passe qui fait glisser sont perdus) |
| OneDrive | Lecteur de la personne (`/me/drive/root/delta`) par défaut, `/drives/{id}/root/delta` avec `drive_id` ; premier passage par `token=latest` (curseur seul, l'existant n'est pas énuméré) |
| Clés des éléments Graph et Drive | Empreinte bornée (`fn::utils_cache_key`) de l'identifiant et de la version (`changeKey`, `eTag`, instant du changement de Drive) : chaque version signalée une fois, retraits compris (comme l'agenda Google) |
| Données rangées | Résumés bornés (sans corps de message, participants, ni objet Stripe) : un élément de plus de 64 Kio ferait échouer toute la passe, sans fin |
| Curseur de Stripe | Plus grand `created` vu (secondes) porté de page en page dans la page suivante (`top`) ; premier passage sur une page, curseur « 0 » sans événement (tout ce qui arrive ensuite est nouveau) ; types filtrés sans joker (`types[]`) |
| Jeton refusé par Drive | `404`, ou `400` dont l'erreur porte sur `pageToken` → `CONNECT_POLL_CURSOR_INVALID` ; tout autre `400` reste un refus compté |
| Paramètres de `fn::connect_trigger_update` | `{ poll, interval_seconds }` (identifiant `poll` des autres fonctions) plutôt que `{ tenant, subscription }` du plan §12 ; rend l'abonnement entier |
| Prochaine passe après un changement d'intervalle | Recalculée depuis la dernière passe réussie ; inchangée avant le premier passage, pendant une passe inachevée et pendant un recul après des échecs ; garde de la table limitée à ce changement |
| Fonctions des reprises | `fn::connect_remote_cleanup_record` à paramètres `{ cleanup, generation, outcome, code }` (garde de génération en plus du plan) ; ouverture par les fonctions qui journalisent déjà l'échec (`_remote_delete_record` avec `retry`, `_previous_removed`) dans la même transaction ; garde du jeton par `fn::connect_connection_cleanup_hold` (ajoutée) ; connexions à finir rendues par `_due` (`released`) |
| Réservation des reprises | Sous bail à génération (5 minutes), une reprise à la fois juste avant son appel (`fn::connect_remote_cleanup_claim`, comme `fn::connect_poll_claim`), 20 par passe ; code `CONNECT_CLEANUP_FENCED` ajouté (thème webhooks). Correction de revue : une réservation de tout le lot d'avance faisait échoir les suivantes derrière un appel lent, et leur issue était refusée |
| Recul | 5 minutes, doublé à chaque échec, 24 heures au plus ; abandon quand l'essai suivant dépasserait l'échéance de 7 jours |
| Tant que le jeton existe | Reprises faites pour une connexion active, en erreur de renouvellement ou supprimée au jeton gardé ; à réautoriser ou révoquée : attente jusqu'à l'échéance, puis abandon |
| Renouvellement pendant la garde | `fn::connect_refresh_claim` accepte une connexion supprimée au jeton gardé (Microsoft : jeton d'une heure) ; un échec laisse l'état `deleted` (jamais réautorisée ni abandonnée) |
| Ancien abonnement d'une rotation | Sur un point retiré ou expiré, confié aux reprises (`deferred`) au lieu de l'abandon au dernier essai ; sur un point actif (fin du chevauchement), trois essais puis abandon, inchangé ; paramètre `last_attempt` retiré |
| Secrets de signature pendant la garde | Détruits aussitôt (inutiles à la suppression chez le fournisseur) ; seul le jeton est gardé |
| Abonnement neuf orphelin | Échec de la suppression d'un abonnement créé pendant une création ou une rotation abandonnée : journalisé et compté, sans reprise (hors du plan) |
| Révocation à la fin de la garde | Par la tâche `connect.purge` (Rust) aussitôt les reprises finies ; une destruction faite par la purge SurrealQL après la garde (tâche arrêtée) ne révoque pas, comme avant |
| Sonde | Reprises à faire en information ; en retard de plus de 2 heures (tâche arrêtée) : « dégradé » |

## Décisions prises en PR A4, absentes du plan (validées par le CTO le 2026-12-02)

| Point | Décision |
| :--- | :--- |
| Nouveau secret d'une rotation | Rangé dans une **nouvelle fiche** (`…/signing_secret_r<rang>`) plutôt qu'en nouvelle version de la même fiche : `fn::secrets_consumer_secret_destroy` (plan §5.4) détruit une fiche entière, et `lyxal_secrets` refuse de détruire une version étiquetée (`previous`) |
| Paramètres | `{ webhook, overlap_seconds }` (identifiant `webhook` des autres fonctions, organisation lue sur le point) plutôt que `{ tenant, endpoint, … }` du plan §12 |
| Étapes | Bascule et abandon par deux fonctions de la session système (`fn::connect_webhook_rotate_commit`, `_rotate_abort`) en plus de `_begin` et `_finish` du plan ; rotation restée en attente 15 minutes abandonnée par la purge |
| Une rotation à la fois | Refusée pendant une rotation en attente **et** pendant le chevauchement (`CONNECT_WEBHOOK_ROTATION_IN_PROGRESS`) : jamais plus de deux secrets acceptés, plus le nouveau en attente |
| Nouveau secret accepté tôt | Le secret d'une rotation en attente est accepté dès son rangement (un canal Google neuf envoie son message `sync` avant la bascule) |
| Ancien abonnement | Décision du CTO du 2026-12-02 : ancien abonnement supprimé à la fin du chevauchement (et non plus juste après la bascule), par la tâche `connect.purge` avant la destruction de l'ancien secret, pour que ses renvois (nouvelles tentatives de Stripe) ne soient pas perdus ; gardé dans `previous_subscription`, jamais renouvelé ; suppression au mieux (échec journalisé et compté, repris à la purge suivante, abandonné au troisième essai) ; supprimé aussi au retrait du point et à la suppression de la connexion ; rien pendant une bascule à issue inconnue. `connect.purge` devient pour cela une tâche handler (`PurgeHandler`) |
| Échec après une modification en place | Crochet GitHub et webhook Brevo : l'ancien secret leur est renvoyé si la bascule échoue ; abandon (nouveau secret détruit) seulement si ce rendu est confirmé |
| Issue inconnue d'une modification en place (relecture de la PR A4) | Un nouveau secret envoyé (envoi marqué `rotation.remote_at`) n'est jamais détruit sans confirmation que le fournisseur garde l'ancien : écriture idempotente réémise une fois, puis ancien secret rendu ; rien de confirmé : bascule « à issue inconnue » (deux secrets acceptés, ancien sans échéance et jamais purgé, compté, journalisé `webhook.rotate_unsettled`), confirmée par la tâche horaire `connect.webhook_renew` qui réécrit le secret en service (`webhook.rotate_settled`, ancien accepté encore une heure au moins) ; la purge bascule à issue inconnue, au lieu de l'abandonner, une rotation marquée restée en attente. Choix le plus sûr : un secret de trop accepté un temps borné par la confirmation, plutôt qu'un secret détruit que le fournisseur utilise (livraisons refusées sans fin) |
| Réponse `5xx` d'une modification en place | Classée issue inconnue (`CONNECT_OUTCOME_UNKNOWN`, comme `lyxal_outbound` le dit d'une écriture) pour le seul `PATCH` GitHub et `PUT` Brevo d'une rotation ; les créations gardent `CONNECT_WEBHOOK_SUBSCRIPTION_FAILED` (un abonnement neuf orphelin ne reçoit que des messages refusés) |
| Secret reçu à la poignée de main | Origine `handshake` ajoutée à la liste fermée (Asana, Notion) ; reçu une seule fois (premier rangé et confirmé), jamais changé par une rotation ; un point qui l'attend refuse tout autre message |
| Réservation du secret de la poignée de main (relecture de la PR A4) | Réservation à jeton et échéance de 5 minutes, `secret_learned_at` posé après le rangement réussi : une réservation laissée par un nœud arrêté échoit et la poignée de main suivante la reprend (rien à faire pour la purge) ; écriture du coffre-fort bornée à 30 s (bien en deçà de l'échéance, pour qu'une écriture partie n'arrive pas après la reprise par un autre envoi) ; confirmation au seul jeton de la réservation en cours |
| Jeton de vérification de Meta | Tiré par Lyxal (`OsRng`) et gardé dans la fiche du point, rendu à la création et au réaffichage, **jamais égal au secret de signature** (le plan disait « égale le secret » : le secret de l'application Meta passerait dans l'adresse d'une requête `GET`) |
| Jeton de Notion | Réaffiché par la route de l'adresse (lecture tracée), puisque Notion demande de le recopier |
| Réaffichage | Point actif seulement (`CONNECT_WEBHOOK_STATE_INVALID` sinon) ; compté sur le point et journalisé par un événement de la table |
| Codes de la déclaration | `CONNECT_SIGNATURE_INVALID` (paramètres incohérents) et `CONNECT_HANDSHAKE_REQUIRED` (origine `handshake` sans poignée de main qui le porte, ou l'inverse), refus du contrôle de publication comme les autres `CONNECT_*_REQUIRED` |
| Corps de formulaire | Clé `body_format` (`json`, `form`) ajoutée à la déclaration d'un déclencheur, pour Twilio (`url+sorted_params`) |
| Préfixe d'un jeton | Les espaces entre le préfixe et le jeton sont ignorés (`Bearer` ou `Bearer ` : le moteur du Core retire l'espace final d'un texte déclaré) |
| `GET` hors poignée de main | `404` identique à une adresse inconnue (rien ne révèle le point) |
| Abonnements du lot B | Écrits d'après la documentation publique (chemins par défaut `webhooks`, `webhook_subscriptions`, `graphql.json` ; identifiant et secret lus à plusieurs pointeurs), à confirmer à la PR B |
| Versions | Paquets gardés en `0.1.0` (pré-production, bases recréées) |

## Décisions prises en PR A3, absentes du plan (validées par le CTO le 2026-12-02)

| Point | Décision |
| :--- | :--- |
| Droit de création | `connect.connection.manage` seulement : une clé déléguée peut incarner tout utilisateur du domaine (comme le connecteur HTTP générique) |
| Compte de service gardé à part | Champ `service_account` (`READONLY`, schéma fermé) plutôt que `config` (modifiable) : un autre utilisateur incarné demande une nouvelle connexion (décision du CTO, plan §15 point 6) |
| Compte extérieur | Lu par « qui suis-je » ; un utilisateur déjà relié par une autre connexion de l'organisation (OAuth par code, par exemple) : `CONNECT_CONNECTION_EXISTS` |
| Portées | Choisies à la création, réunies aux portées par défaut du moyen, contrôlées à chaque appel comme `oauth2_code` (aussi pour les déclencheurs et points d'arrivée) |
| Valeur rangée | Seuls `client_email`, `private_key_id` et `private_key`, pas le fichier entier, sous la sorte `private_key` de `lyxal_secrets` |
| Refus de Google | `unauthorized_client`, `invalid_scope`, `access_denied` → `CONNECT_SCOPE_MISSING` ; le reste → `CONNECT_REMOTE_AUTH_FAILED` |
| Révocation | Aucune chez le fournisseur (`unsupported` au journal) |
| Publication | `oauth2_jwt_bearer` : `token_url` exigé, `authorize_url` et `revoke_url` refusés |
| Route | Clé dans `credentials.service_account_key` (texte ou objet JSON), `subject` et `scopes` au premier niveau |
| Portées par défaut | `openid` et `email` (essai par `userinfo`) : acceptation par Google pour un compte de service à confirmer aux essais réels |

## Décisions prises en PR A2, absentes du plan (choix prudents, soumis au CTO)

| Point | Décision |
| :--- | :--- |
| GraphQL | Exécution des opérations GraphQL (L44) faite en A2, comme le nomme `.agents/AGENTS.md` §6 ; la chaîne de génération reste en G2 |
| Valeurs des étiquettes | Gardées dans `address`, retirées de `config`, fixées à la création : une autre valeur enverrait les identifiants vers un autre compte du même domaine ; nouvelle valeur = nouvelle connexion ; une réautorisation reprend les valeurs `config` et relit les valeurs `token` |
| Étiquette `token` | Valeur nue (label ou segment) ; une adresse complète rendue par le point de jeton (`instance_url`) attend le lot qui la demande |
| Étiquette dans le chemin | Caractères non réservés, points compris (domaine d'un locataire Microsoft) ; « ni `.`, `/`, `@`, `:` » vaut pour l'hôte |
| Essai par moyen | `test` et `whoami` déclarables dans une entrée `auth`, à la place de ceux de l'en-tête (une connexion d'application n'a pas d'`/me`) |
| En-tête choisi | Clé `header_config` du moyen `api_key_header` (nom du champ de configuration), connecteur à adresse choisie seulement |
| `connect_app` | Lisible du compte de service `connect.worker` (étiquettes `app` au renouvellement et à la révocation ; aucune valeur secrète) |
| Route des connexions | Connexion `oauth2_client_credentials` créée sans `credentials` (elle en exigeait : défaut corrigé) |
| Versions | Paquets gardés en `0.1.0` (pré-production, bases recréées) |
| OAuth du connecteur HTTP générique : compte extérieur | Pointeurs `account_id_pointer` et `account_label_pointer` des réglages de l'application propre ; sans pointeur (ou champ absent de la réponse), compte `app:<clé de l'application>` (une seule connexion par application, aucune opération « qui suis-je » générique) |
| OAuth du connecteur HTTP générique : portées | Portées permises et demandées par défaut = `settings.scopes` de l'application propre (aucune portée déclarée par le paquet) |
| OAuth du connecteur HTTP générique : refus de destination | Un point de jeton ou de révocation refusé par le contrôle de `lyxal_outbound` rend `CONNECT_DESTINATION_FORBIDDEN` (et non `CONNECT_REMOTE_AUTH_FAILED`), pour tous les connecteurs |
| OAuth du connecteur HTTP générique : assertion JWT | Moyen `oauth2_jwt_bearer` refusé pour un connecteur à adresse choisie (`CONNECT_AUTH_MODE_UNSUPPORTED`) |

## Décisions prises en PR A1 bis (performance du catalogue, accord du CTO)

| Point | Décision |
| :--- | :--- |
| Fermetures | Une fermeture SurrealQL recopie son contexte à chaque appel, et lire une variable la recopie : les fermetures ne lisent que des variables courtes (mesuré : 6,2 s pour 1 500 appels qui lisaient le paramètre du paquet, 0,23 s sans) ; le tableau des opérations est lu le moins possible |
| Écriture en masse | Une instruction `INSERT` de toutes les lignes d'un paquet, à l'enregistrement (`ON DUPLICATE KEY UPDATE listed = true`) comme à l'installation (déclaration, schéma d'entrée et date ajoutés aux lignes enregistrées, lignes créées pour une publication à chaud) |
| Contrôle des opérations | `fn::connect_operations_register`, une fois pour le paquet : forme par `fn::validation_fields_execute` colonne par colonne (identifiants, services, effets, portées, libellés, déclarations), schémas d'entrée par les primitives (`fn::validation_array_objects`) hors du rapport (13 s dans le rapport pour un paquet de 16 Mio, 2,5 s hors), chaque définition distincte d'un champ d'entrée vérifiée une fois par `fn::validation_object_execute`, 25 par appel (le moteur rapproche les définitions identiques ; 1,3 ms par définition distincte) |
| Recherche | Un seul texte `search` (français et anglais réunis) et un seul index BM25 par table (`connect_operation`, `connect_package`, `connect_definition`), analyseur `connect_search` aux deux racines (`snowball(french)` puis `snowball(english)` : « factures » et « facture », « invoices » et « invoice » ont la même racine) |
| Pertinence | `search::score` rétabli ; il exige une variable simple dans la condition `@1@` (`$p.query` refusé par 3.3.4 : « no MATCHES clause found »). Classement des 500 premières opérations trouvées (un mot présent dans 51 000 opérations : 25 ms, contre 1,1 s pour les classer toutes) ; `partial` dit qu'il y en avait plus |
| Connecteurs non permis | Écartés dans la condition, avant la limite et la fenêtre de 500 ; règle de `fn::connect_enabled` écrite dans la condition (un appel de fonction par ligne lue : 70 ms de plus pour 1 000 lignes) ; exception documentée acceptée par le CTO (2026-12-01) |
| Démarrage de `lyxal_runtime` | Inchangé (`INFO FOR DB` lu une fois au démarrage) : voir `implementation_plan.md`, « A1 bis » |

## Décisions prises en PR A1, absentes du plan (choix prudents, soumis au CTO)

| Point | Décision |
| :--- | :--- |
| Cas enregistrés | Gardés dans `tests/fixtures/recorded/<id>/`, pas dans `connectors/<id>/tests/` : le paquet ne contient que ce qui s'installe (son empreinte ne change pas avec les essais) |
| Lignes d'opérations | `connect_operation` par `[connecteur, version, opération]`, avec `listed` (version la plus récente de la majeure) ; déclaration complète écrite à l'installation seulement ; `fn::connect_package_get` ajoutée (lecture d'un paquet du catalogue) |
| Littéral échappé | `{ "$value": x }` : un texte qui ressemble à une liaison reste littéral |
| Page suivante | Clé = nom du paramètre (`{ <param>: valeur }`), `{ url }` pour une adresse complète, `{ cursor }` pour `continue_operation` ; l'opération de suite reçoit la page pour entrées |
| Publication à chaud | Corps JSON `{ files: { chemin: texte } }` (pas d'archive tar : aucune dépendance de lecture d'archive) ; paquet enregistré au catalogue **après** son installation réussie |
| Installation à l'activation | Faite par les routes de l'hôte qui créent une connexion ou un point d'arrivée (`oauth/start`, `connections`, `endpoints`) ; paquet absent du catalogue : rien n'est fait, la fonction SurrealQL suivante rend l'erreur. Une application OAuth se crée avant l'installation (`fn::connect_app_create` lit les moyens dans l'en-tête du paquet enregistré), puisque le parcours OAuth qui installe le paquet l'exige |
| Nouvelle release | Tâche `connect.catalog_install` chaque nuit (03:17 UTC) et lancée une fois (clé unique) par l'annonce de la release (plan §17.52) |
| Portées connues | Champ `scopes` de `connect_definition` (réunion des portées des opérations), lu par le parcours OAuth |
| Sonde | Tables du module seulement, par `INFO FOR TABLE` (décision L41) ; le contrôle des tables déclarées par tous les fichiers de l'hôte est retiré |
| Liasse | Le champ `bundle` (paquet compressé en Base64) remplace le texte `source` ; pas de dossier `migrations/` (le module n'en a pas : ses fichiers `schema/` sont le schéma) |
| Codes de refus | `CONNECT_PACKAGE_INVALID` pour les règles du paquet (disposition, JSON, déclaration, taille hors fichier SurrealQL) ; `CONNECT_DEFINITION_FORBIDDEN_STATEMENT` pour les fichiers SurrealQL |
| Profils | Un profil d'exécution par connecteur et majeure (débit, authentification), pas par service |

## Décisions prises en PR 5, absentes du plan (choix prudents, soumis au CTO)

| Point | Décision |
| :--- | :--- |
| Droit des abonnements d'interrogation | `connect.webhook.manage` (aucune permission nouvelle) : les déclencheurs par interrogation alimentent la même boîte d'arrivée que les webhooks ; l'abonné doit en plus pouvoir utiliser la connexion |
| Au nom de qui | L'auteur de l'abonnement, une personne ; ses droits d'usage sont contrôlés à chaque passe par `fn::connect_operation_prepare` (perdus : passe en échec comptée) |
| Une page par appel | `ConnectClient::execute` avec `max_pages: 1` et une écriture par page : un lot borné par page, la réservation prolongée de page en page ; 10 pages au plus par passe |
| Réservation au fur et à mesure | Un abonnement réservé à la fois, juste avant sa passe (plutôt qu'un lot réservé d'avance dont les dernières réservations échoiraient pendant les passes des premières) ; `since` écarte ceux déjà réservés pendant l'exécution, une passe arrêtée au plafond de pages reprend à l'exécution suivante |
| Déduplication `timestamp` | Repère `high_water` fixe pendant une passe, maximum de ses pages gardé à part (`pass_high_water`) et promu à la fin de la passe complète : l'ordre des pages du fournisseur est indifférent ; curseur refusé : maximum de la passe effacé |
| Clé de l'Agenda | Empreinte SHA-256 bornée et stable de l'identifiant et de la date de modification (`fn::utils_cache_key`, primitive pure de la liste blanche) : un identifiant de 1 024 caractères ne bloque plus l'abonnement ; Gmail garde l'identifiant du message (entier de 64 bits en hexadécimal, 16 caractères au plus) |
| Curseur | Gardé à la fin de la passe seulement (dernière page) ; page suivante gardée pour reprendre une passe inachevée avec le même curseur |
| Contrat de l'opération de liste | Sortie `{ items: [{ key, at, type, data }], cursor }` ; entrée `cursor` déclarée par l'opération ; `CONNECT_POLL_CURSOR_INVALID` ajouté à la liste fermée des codes des fonctions de réponse |
| Premier passage | Les clés rendues au premier passage sont notées dans `connect_poll_seen` ; un premier passage qui donne un curseur est relu une fois depuis ce curseur (p8-corr) ; rien n'est rangé ni signalé |
| Événement | Un `connect.trigger.items` par page porteuse de nouveautés (lot), avec les identifiants des messages ; pas un événement par élément |
| Boîte d'arrivée | Champs `poll` et `source` ajoutés ; `webhook` devenu facultatif ; déduplication par `[source, identifiant]` ; `connect.webhook.received` seulement pour un webhook |
| Échecs | Intervalle doublé à chaque échec de suite (6 h au plus) ; une connexion inutilisable suspend ses abonnements sans échec compté |
| Sonde | « Dégradé » si un abonnement d'une connexion active est en retard de plus de 15 minutes sans réservation (la tâche ne tourne plus) ou en échec 5 passes de suite au moins ; la réservation au fur et à mesure ne laisse aucun abonnement réservé sans passe en cours (un retard compté est donc bien une tâche arrêtée ou débordée) |
| Lancement immédiat | Par la session système de l'hôte après l'abonnement (le droit `connect.worker` de la tâche n'est pas celui de l'abonné) ; seulement si le nœud a l'exécutant |
| Agenda Google | Premier passage par synchronisation complète (sans `timeMin`, `singleEvents` absent : condition du `syncToken`, de mémoire, à confirmer en PR 6) |
| Suppression d'une connexion | Contexte `teardown` : sans contrôle du droit de l'auteur du point ni du connecteur permis (la suppression est autorisée par `fn::connect_connection_delete`) ; échecs journalisés (`webhook.remote_delete`) et comptés par nœud |

## Décisions prises en PR 4, absentes du plan (choix prudents, soumis au CTO)

| Point | Décision |
| :--- | :--- |
| Routes de gestion des points d'arrivée | `POST /api/v1/connect/endpoints` et `DELETE /api/v1/connect/endpoints/{id}` (session) : la clé de l'adresse et le secret sont tirés et rangés par Rust ; `endpoints` plutôt que `webhooks` pour ne pas confondre avec l'adresse de réception |
| Webhook générique | Connecteur `webhook` de réception seule (`destination: "none"`, sans opération ni connexion) : le point d'arrivée appartient à l'organisation (`fn::connect_webhook_create` avec `connector`) ; deux déclencheurs, HMAC-SHA256 horodaté (`X-Lyxal-Signature`, `X-Lyxal-Timestamp`) et jeton partagé (`X-Lyxal-Token`) |
| Vérification `none` | Retirée de la liste fermée : aucun webhook n'est reçu sans signature ni jeton |
| Secret de l'abonnement | Le cycle de vie des abonnements (Google, Microsoft, Stripe) est écrit en Rust (schémas spéciaux), pas en opérations de connecteur : le jeton du canal, le `clientState` et le secret rendu par Stripe ne passent jamais par une fonction SurrealQL ; schéma `stripe_webhook_endpoint` ajouté à la liste fermée |
| Clé de l'adresse gardée | Rangée avec le secret de signature (`{ secret, key }`) pour recréer un canal Google ou un abonnement Microsoft disparu à la même adresse ; la base n'en a que l'empreinte |
| Au nom de qui | Les abonnements sont tenus au nom de l'auteur du point d'arrivée (`created_by`), dont le droit d'usage de la connexion est contrôlé à chaque appel ; l'auteur parti, le renouvellement échoue et l'abonnement expire |
| Webhook d'application sans connexion | Message d'un espace sans connexion de l'application : `200`, rien de rangé (compté `unrouted` par la sonde), pour que le fournisseur ne le réessaie pas |
| Identifiant d'un événement Microsoft | Les notifications Graph n'en portent pas : empreinte SHA-256 de l'élément |
| Débit | Fenêtres d'une minute en mémoire par nœud, par IP puis par point d'arrivée, 10 000 au plus chacune (pleine : une clé nouvelle passe sans être comptée, l'autre plafond s'applique toujours) |
| Suppression d'une connexion | Remplacée en PR 5 par la décision du CTO : abonnements supprimés chez le fournisseur d'abord (« Suppression d'une connexion et abonnements chez le fournisseur ») |
| Sonde | « Dégradé » à 20 refus de signature ou d'horodatage au moins en 5 minutes, s'ils dépassent les messages acceptés ; abonnements en retard de renouvellement comptés par `fn::connect_health` |

## Autorisation, jetons et connexions (PR 2)

**Parcours OAuth** (`OAuthFlow`, décision L13), pour les routes de l'hôte :

1. `start` (session de l'utilisateur) : `state` (256 bits), vérificateur PKCE et témoin de
   navigateur tirés par `OsRng` (`lyxal_outbound`) ; `fn::connect_oauth_begin` range les
   empreintes SHA-256 (`lyxal_crypto`) du `state` et du témoin et le vérificateur ; l'adresse du
   fournisseur est fabriquée par `lyxal_outbound` (PKCE `S256` sauf `pkce: "none"`, séparateur des
   portées et paramètres propres déclarés par la définition) ; l'hôte pose le témoin dans le
   cookie `__Host-lyxal_connect_oauth`.
2. `callback` (sans session) : `fn::connect_oauth_consume` (usage unique, 10 minutes, témoin
   identique) ; `iss` comparé à l'émetteur déclaré (`issuer`) s'il est renvoyé ; secret client lu
   dans `lyxal_secrets` (`{ client_secret }`) ; échange du code par `lyxal_outbound` à l'adresse
   fixe `token_url` de la définition (`client_secret_basic` par défaut, `client_secret_post` si
   déclaré) ; compte extérieur lu aux pointeurs JSON `token_fields.account_id` et
   `.account_label` de la réponse du point de jeton (sans les jetons) ; pour une réautorisation,
   **même compte vérifié avant d'écrire** (`CONNECT_OAUTH_ACCOUNT_MISMATCH`) ; jetons rangés
   (`{ access_token, refresh_token, token_type, expires_at, scope }`) dans une fiche
   `managed_token` au chemin `connect/connections/<clé>/credentials` ; `fn::connect_oauth_complete`
   (portées réellement accordées). Tout échec conclut le parcours par `fn::connect_oauth_fail`
   (journalisé, code seulement) ; une nouvelle connexion refusée (compte déjà relié) voit ses
   jetons purgés. Sans `token_fields` dans la réponse, le compte est lu par l'opération « qui
   suis-je » (voir « Exécution d'une opération »).

**Jetons** (`TokenSource`, décision L12) : jeton servi seulement pour une connexion
active ou en erreur de renouvellement (état contrôlé avant le cache et le coffre-fort ; à
réautoriser : `CONNECT_REAUTH_REQUIRED` ; en attente, révoquée ou supprimée :
`CONNECT_CONNECTION_STATE_INVALID` ; cache vidé) ; jeton d'accès gardé en mémoire par nœud,
clé `(connexion, version du secret)`, jusqu'à l'échéance moins la marge (5 min) ; à moins de la
marge, renouvelé d'abord. Renouvellement sous réservation à génération (`fn::connect_refresh_claim`,
30 s), **prolongée toutes les 10 s pendant l'échange** (`fn::connect_refresh_extend`, gardé par la
génération) : les reprises de `lyxal_outbound` sur `429` et `Retry-After` (jusqu'à 60 s) ne la
laissent pas échoir ; réservation perdue : échange abandonné. Une réservation tenue (ou prise au
même instant : conflit de transaction) fait attendre l'issue de l'autre nœud, comparée à l'état lu
avant la tentative, sans second appel au fournisseur. La nouvelle valeur est scellée par
`lyxal_secrets` (`SecretsClient::seal_managed_token`) puis écrite par
`fn::connect_refresh_complete` **dans la transaction qui vérifie la réservation** (contrat public
`fn::secrets_version_add`, numéro de version attendu) : un nœud qui a perdu sa réservation, ou un
écrivain en retard sur une valeur plus récente, n'écrit rien (`CONNECT_REFRESH_FENCED`). Une
valeur plus récente écrite pendant l'échange (nouvelle autorisation : numéro de version scellé
différent de celui qui suit la valeur échangée) ou entre le scellement et l'écriture
(`SECRETS_VERSION_CONFLICT`) reste en place : ce n'est **ni un succès ni un échec** du
renouvellement, la réservation est libérée sans rien compter (`fn::connect_refresh_release`).
`invalid_grant`, ou jeton de renouvellement changé chez le fournisseur mais non rangé →
`reauth_required` ; autre échec compté (`fn::connect_refresh_fail`, abandon après
`refresh_failure_days`, code `CONNECT_REFRESH_FAILED`). `refresh_once` : sans attente (tâche de
fond).

**Connexions** (`Connections`) : connexion par clé, Basic ou Bearer créée au nom
de l'appelant (`pending`), valeur saisie rangée par la session système dans une fiche ordinaire
(`api_key`, `password` ou `token`, journal complet, `lyxal_connect` seul consommateur ; une
écriture en échec retire la connexion), puis activée par son opération d'essai
(`ConnectClient::test`) ; révocation au nom de l'appelant puis au mieux chez le
fournisseur (RFC 7009, jeton de renouvellement d'abord, issue au journal) ; suppression :
révocation au mieux (si pas déjà révoquée), puis destruction du secret
(`fn::connect_connection_secret_destroy`, session système) — `managed_token` purgé aussitôt
(validé par le CTO), secret saisi purgé aussitôt aussi
(`fn::secrets_consumer_secret_destroy` de `lyxal_secrets`, décision du CTO), sans
protection contre la purge, comme les secrets de signature de ses points d'arrivée (retirés avec
elle) — notée sur la connexion (`secret_destroyed_at`). Destruction refusée par le coffre-fort : connexion supprimée, secret
marqué restant (`CONNECT_SECRET_UNAVAILABLE`) ; la suppression est rejouable (révocation et
destruction retentées) et `connect.purge` reprend la destruction.

**Tâches** (`tasks`, déclarées par `seeds/connect_tasks.surql`, planifiées par le hook
d'installation) : `connect.refresh` (handler `RefreshHandler`, toutes les 15 minutes : connexions
de `fn::connect_refresh_due`, renouvelées une à une sans attente) ; `connect.webhook_renew`
(handler `WebhookRenewHandler`, toutes les heures : abonnements de `fn::connect_webhook_renew_due`,
voir « Webhooks entrants ») ; `connect.poll` (handler `PollHandler`, chaque minute, et tout de
suite pour un abonnement neuf : passes des abonnements d'interrogation, voir « Déclencheurs par
interrogation » ; inscrit seulement avec l'exécutant) ; `connect.purge` (handler `PurgeHandler`,
toutes les heures : anciens abonnements des rotations supprimés chez le fournisseur à la fin du
chevauchement, puis `fn::connect_purge_due` : aussi les secrets des connexions supprimées et des points d'arrivée retirés ou expirés
depuis plus de 15 minutes et restés à détruire, comptés dans `secrets_destroyed` et
`secrets_failed`). Aucun `tokio::spawn`.

**Sonde** (`ConnectHealthCheck`) : résumé `fn::connect_health` illisible → « malade » ; base hors
mode strict (avec le nombre de tables absentes des tables déclarées par les manifestes de l'hôte,
`declared_tables`), connexions abandonnées, renouvellement échu depuis plus d'une heure, messages
reçus en attente depuis plus d'une heure, abonnements de webhooks en retard de renouvellement
(échéance à moins d'une heure, ou demande du fournisseur de plus d'une heure), refus de webhooks
répétés sur le nœud (20 au moins en 5 minutes et plus que de messages acceptés), abonnements
d'interrogation d'une connexion active en retard (dus depuis plus de 15 minutes sans réservation
en cours, chaque abonnement étant réservé juste avant sa passe : la tâche `connect.poll` ne tourne
plus ou ne suffit plus) ou en échec répété (5 passes de suite au moins)
→ « dégradé » ; versions publiées à chaud, abonnements d'interrogation actifs, suppressions
d'abonnements chez le fournisseur en échec sur le nœud : information. Seuils choisis pour ne
signaler qu'une panne durable : une passe planifiée chaque minute rattrape un retard en moins de
15 minutes, et 5 échecs de suite couvrent au moins 2 h 30 d'intervalles doublés pour un
déclencheur de 5 minutes.

## Décisions prises en PR 3, absentes du plan (choix prudents, soumis au CTO)

| Point | Décision |
| :--- | :--- |
| Compte extérieur par « qui suis-je » | Clé de données `whoami: { operation }` ; la sortie de l'opération porte `{ account_id, account_label }`. Appelée après l'essai d'une connexion par clé et au retour OAuth sans `token_fields` ; en échec, l'autorisation échoue (rien n'est écrit) |
| Essai d'une connexion | `fn::connect_operation_prepare({ test: true })` : opération d'essai ou « qui suis-je » seulement, connexion `pending` ou `error` permise, propriétaire titulaire de `connect.connection.create` admis ; activation réservée aux connexions par clé (une connexion OAuth se réautorise) |
| Corps `multipart/related` | Encodeur `multipart_related` ajouté à la liste fermée (téléversement Google Drive) : SurrealQL n'a pas de sérialisation JSON |
| Renouvellement concurrent d'une nouvelle autorisation | La version écrite doit suivre celle de la valeur échangée ; une valeur écrite pendant l'échange est plus récente et reste en place (ni succès ni échec, réservation libérée), au lieu d'être remplacée |
| Connecteur HTTP générique | Moyens : aucun, Bearer, Basic, clé dans `X-API-Key` ou `?api_key=` ; `request` est une écriture (jamais rejouée après un `5xx`) ; nom d'en-tête choisi et OAuth 2.0 à adresses saisies faits en A2 (« Adresses paramétrées et GraphQL ») |
| `client_credentials` | Exécuté (jeton en mémoire seulement), mais aucun connecteur de la V1 ne le déclare : l'adresse de jeton de Microsoft dépend du locataire |
| Débit | Seau de `lyxal_outbound` (rafale du double du débit) : `burst` des données non lu |
| Mesures (`ConnectMetrics`) | Durées rendues par chaque appel (`CallTimings`) ; compteurs exportés plus tard |
| Dates des agendas | Règle `regex` du Core (date et heure ISO 8601, décalage facultatif, fuseau `time_zone` à part) : la règle `iso8601` exige un décalage |
| Création d'une connexion par clé (route) | Rend la connexion **après** son essai (`active`, ou `pending` avec `last_test_ok` et `last_error_code`) ; `auth_mode: none` sans `credentials` |

## Garde-fous et constats sur SurrealDB 3.3.4 (PR 1)

Vérifiés en tête de PR 1, sur le binaire `surreal` 3.3.4 et le moteur embarqué :

| Point | Constat | Décision |
| :--- | :--- | :--- |
| Utilisateur VIEWER | Lit **toutes** les tables sans leurs permissions (ligne et table) ; écrit dans une table dont les permissions le laissent faire ; `fn::auth_session_valid` le prend pour la **session système** (ni `$session.ac` ni `$auth`) | **Écarté** (alternative du plan) : accès d'enregistrement `lyxal_connect_runner` (`TYPE RECORD WITH JWT`, HS256), utilisateur `connect_runner:runner` sans aucun droit ; ses lectures et écritures suivent les permissions, il n'est jamais la session système. Exception : la ligne en service de `connect_definition` (empreinte lue dans l'instruction de l'appel) |
| Écriture sous l'identité sans droits | Refusée en silence (la fonction continue) ; la table est définie si elle n'existe pas | Écritures interdites par le contrôle des fichiers SurrealQL ; essais `tests/connectors/test_echo.test.surql` et `tests/it/runner.rs` |
| Mode strict | `DEFINE DATABASE … STRICT` : toute table non définie est refusée (écriture et lecture). Le banc SurrealQL installait `lyxal_core` en entier (définitions d'erreurs comprises) avant `lyxal_error` ; l'installation du socle par le runtime (`install_foundation`, phase par phase) était déjà dans le bon ordre | **Décision L31, PR 2** : `lyxal_runtime::schema::install_foundation` passe la base en mode strict avant toute écriture (hôtes `lyxal-server` et `lyxal-groupware`) ; le banc SurrealQL crée ses bases en mode strict avec le même ordre du socle ; la sonde contrôle le mode strict (`INFO FOR NS`) et la présence des tables du module (`INFO FOR TABLE`, décision L41) |
| `DEFINE FUNCTION` dans une transaction annulée | Défait, comme les `REMOVE FUNCTION` (serveur et moteur embarqué) | Installation en une transaction (essai `refused_publication_keeps_previous_functions`) |
| Analyseur SurrealQL dans le SDK 3.3 | `surrealdb::parse` n'expose que `value` ; l'analyseur d'instructions (`surrealdb-syn`) n'est pas exposé par le SDK | Contrôle par découpage lexical propre (`checker/lexer.rs`) ; syntaxe vérifiée ensuite par la base |
| `TIMEOUT` d'instruction | Un serveur rend l'erreur au client, **mais continue** une boucle pure jusqu'à son terme ; le moteur embarqué ne l'interrompt pas (et un délai `tokio` ne préempte pas un calcul qui ne rend pas la main) | Décision L32 : le contrôle refuse toute boucle (`FOR`, plage non littérale, générateur aux arguments non littéraux, appel récursif, fermeture qui pourrait se recevoir elle-même) ; le calcul d'une fonction est borné par la taille de ses entrées |

Autres garde-fous : contrôle sur liste blanche à la CI, à l'installation et à la publication ;
description de requête contrôlée en Rust (`RequestDescription`, `CONNECT_REQUEST_INVALID`) ;
résultat d'une fonction de réponse limité à `fn::result_ok({ output, next })` ou à un code de la
liste fermée (`CONNECT_CONNECTOR_FAILED` sinon) ; hôte jamais choisi par la fonction ; aucun
secret visible d'elle.

Gardes des champs : les permissions d'une table disent qui écrit une ligne, un `DEFINE EVENT` de
garde dit quels champs. Hors session système (et `connect.worker` pour les connexions, les points
d'arrivée et la boîte d'arrivée), une écriture directe qui sort de ce que font les fonctions
publiques de l'appelant est refusée (`CONNECT_WRITE_FORBIDDEN`) :

| Table | Écriture directe permise |
| :--- | :--- |
| `connect_connection` | Création `pending` sans champ du runtime, propriétaire et auteur = appelant, chemin du secret de la connexion elle-même ; libellé, visibilité, rôles, configuration ; révocation ; suppression. État, portées, compte extérieur, renouvellement, réservation, essais, dernier usage : session système et worker seulement |
| `connect_webhook` | Création active, auteur = appelant, chemin du secret de signature du point lui-même, connexion ou application de la même portée ; ensuite, retrait seulement |
| `connect_inbox` | Prise en compte (`dispatched` ou `failed`, horodatée) |
| `connect_app` | Création au chemin du secret client de l'application elle-même, `dedicated` conforme au connecteur (application propre : organisation, réglages vérifiés, hôtes permis) ; réglages d'une application propre jamais modifiés |
| `connect_oauth_session` | Parcours de l'appelant (identité, session), neuf, 10 minutes au plus ; réautorisation d'une connexion dont il est propriétaire, à sa propre clé. Au retour, une clé de nouvelle connexion qui désigne une connexion existante est refusée (`CONNECT_OAUTH_STATE_INVALID`) |
| `connect_publication` | Publication de l'appelant, 60 s au plus, avec l'assurance exigée par `fn::connect_definition_publish_begin` |

`connect_package`, `connect_operation`, `connect_definition`, `connect_audit` et
`connect_audit_head` n'acceptent aucune écriture d'un utilisateur ; `connect_settings` ne porte que des réglages humains.

## Rust

| Élément | Rôle |
| :--- | :--- |
| `ConnectStore` | Un appel typé d'une ligne par fonction publique (`call_fn`) ; modèles dans `src/models/` |
| `ConnectorPackage` (`package`) | Paquet contrôlé : `check(fichiers, id attendu)` (règles du paquet : `layout`, `json`, `declaration`, `size`, puis celles des fichiers SurrealQL), `from_bundle`, `bundle`, `surql`, `summaries`, `profiles` ; `files_from_bundle`, `files_from_bundle_base64`, `bundle_of`, `fingerprint` ; limites `MAX_*` |
| `ConnectorChecker` | Contrôle d'un fichier SurrealQL de connecteur, `check_functions(texte, id, majeure)` (règles : `size`, `syntax`, `statement`, `prefix`, `keyword`, `function`, `record_literal`, `record_type`, `graph`, `parameter`, `loop`) ; primitives du Core permises : `src/checker/core_allowlist.txt`, comparée aux sources du Core par la CI |
| `PackageRegistry` | `register_embedded(&EmbeddedPackage)`, `register(&paquet, origine, auteur)` → `PackageOutcome { reinstall_needed }`, `view` |
| `DefinitionInstaller` | `install_release(&EmbeddedPackage)` (enregistrement et installation : essais), `ensure_installed(connecteur, majeure)` (activation), `reinstall_stale` → `ReinstallCounts`, `publish(&ConnectStore de l'appelant, fichiers)` → `InstallOutcome` |
| `ConnectorRunner` | `install_access(système, &RunnerKey)` (rejouable), `connect(client, RunnerKey, délai)` (session à part sur la même connexion), `request` (description contrôlée), `response` (résultat contrôlé), fonctions propres ou déclarées (`$op`), chacun avec l'empreinte en service |
| `RunnerKey` | Clé HS256 de l'accès (32 caractères `A-Z a-z 0-9 _ -`), `Debug` masqué ; tirée par `OsRng` pour les essais, lue dans la configuration de l'hôte en PR 2 |
| `Schemes` | Schémas spéciaux connus du binaire (authentification, vérification, poignée de main, encodeur, abonnement), remis à l'enregistrement |
| `ConnectModule` | Descripteur conforme au manifeste ; hook `install` : planifications et annonce des paquets embarqués (`RELEASE_CONNECTORS`) ; `start` : tâche `connect.catalog_install` relancée s'il en reste en attente ; `with_packages` : catalogue réduit, réservé aux essais (`release_packages` choisit par identifiants, identifiant inconnu refusé) |
| `ConnectClient` | `execute(&appelant, ExecuteRequest)` → `ExecuteOutput` / `ExecuteError` ; `test(&appelant, connexion, langue)` → `TestOutcome { ok, code, connection }` ; `whoami_with_token(connecteur, majeure, jeton, secret de l'application)` → `Option<Account>` ; `ConnectClient::new` (exécutant ouvert) ou `::lazy` (exécutant ouvert au premier appel, hôte) ; `ClientParts` |
| `Catalog` | Profils d'exécution (`Profile` : débit `RateSpec`, `RateLevel`), `list` (recherche plein texte des connecteurs installés), `packages` (catalogue publié), `search` (opérations) |
| `encoder` | `encode(nom, valeur)` → `Encoded { content_type, bytes }` : `mime_base64url`, `multipart_related`, `multipart_form_data`, `form_brackets` |
| `lyxal-connect-check` | Binaire de la CI : verdict JSON de chaque paquet (répertoire) ; `--surql` (fichiers SurrealQL seuls, connecteur `essai`) ; `--core-allowlist` |

| `OAuthFlow` | `start(&session de l'appelant, StartRequest)` → `Started { authorize_url, browser_token, session, expires_at }` ; `callback(CallbackRequest)` → `CallbackOutcome { return_to, result }` ; `CALLBACK_PATH` |
| `TokenSource` | `access_token(connexion)` → `AccessToken` (`Debug` masqué), `refresh` (avec attente d'un autre nœud), `refresh_once` (sans attente), `forget` ; réglages `TokenSettings` (marge, attente, durée et prolongation de la réservation) |
| `Connections` | `create_with_credentials(&session, ConnectionCreateParams, StaticCredentials)`, `create_service_account(&session, ServiceAccountConnectionParams)` (clé JSON lue et rangée, `Debug` masqué), `revoke`, `delete` (abonnements chez le fournisseur supprimés d'abord avec `with_webhooks` ; jeton gardé s'il reste des reprises), `finish_held` (connexion au jeton gardé : révocation au mieux puis destruction) |
| `Endpoints` | adresses OAuth déclarées → `FixedUrl` de `lyxal_outbound` (production : HTTPS ; essais : faux service local) |
| `tasks` | `RefreshHandler` (`connect.refresh`), `WebhookRenewHandler` (`connect.webhook_renew`), `PurgeHandler` (`connect.purge` : anciens abonnements des rotations, reprises des suppressions, fin des connexions au jeton gardé, puis `fn::connect_purge_due` ; `PurgeHandler::new(webhooks, connexions, session système, nœud)`), `CatalogInstallHandler` (`connect.catalog_install`), `enqueue_catalog_install`, `ensure_schedules` (dont `connect.poll` chaque minute et `connect.catalog_install` chaque nuit) |
| `Triggers`, `PollHandler` | `Triggers::subscribe(&appelant, TriggerSubscribeParams)` (première passe lancée tout de suite), `update(&appelant, abonnement, intervalle)`, `unsubscribe`, `list` ; `PollHandler` (`connect.poll`) : `poll(abonnement, annulation)` → `PollCounts { claimed, done, emitted, failed, fenced, resets }` ; `PAGES_PER_PASS` |
| `WebhookReceiver` | `open(clé, ip, taille annoncée)` → `Opened` (débit, résolution, `404`, `413`) ou `Reply` ; `handle(&Opened, Incoming { method, url, headers, query, body })` → `Reply { status, content_type, headers, body }` (poignées de main `GET` et `POST`, secret reçu à la poignée de main, secrets acceptés pendant une rotation, vérification, rangement) ; `too_large`, `forget`, `stats` ; `RateLimits` (plafonds par minute), `WebhookStats` (compteurs de la sonde) ; `webhook::verify` (schémas de vérification, `Verification`, `Message`), `webhook::form` (corps de formulaire), `WEBHOOK_PATH` |
| `Webhooks` | `create(&appelant, WebhookRequest)` → `WebhookCreatedOutcome { webhook, url, signing_secret, verify_token }` (adresse, secret et jeton de vérification rendus une fois, `Debug` masqué), `reveal_url(&appelant, point)` → `WebhookUrlRevealed { webhook, url, verify_token, verification_token }`, `rotate(&appelant, WebhookRotateRequest)` → `WebhookRotateOutcome { webhook, signing_secret }`, `delete(&appelant, point)` (échec chez le fournisseur : reprise ouverte), `renew(&RenewDueItem)`, `teardown_connection(connexion)` (abonnements d'une connexion supprimée, au mieux ; échecs confiés aux reprises), `retry_remote_cleanups(nœud, limite)` → `CleanupCounts { removed, failed, abandoned, fenced, released }`, `addressable` |
| `subscriptions` | Cycle de vie des abonnements chez le fournisseur (`google_watch`, `ms_graph_subscription`, `stripe_webhook_endpoint`, `github_hook`, `shopify_webhook_subscription`, `brevo_webhook`, `qonto_webhook_subscription`, `pennylane_webhook_subscription`) par `ConnectClient::call_scheme` ; `rotate` (abonnement recréé ou modifié avec le nouveau secret) |
| `ConnectMetrics` | Mesures du nœud : `call`, `unprepared`, `refresh`, `poll`, `snapshot` → `ConnectMetricsSnapshot` (`CallSeries`, `RefreshMetrics`, `PollMetrics`, `WebhookMetrics`, `LedgerMetrics`) ; `webhook_stats`, `ledger` ; remises à `ConnectClient::with_metrics` et `TokenSource::with_metrics` ; `CallOutcome` (classe d'issue) |
| `UsageLedger`, `UsageWorker` | Totaux par organisation en mémoire (`record`, `pending`, `flush(&ConnectStore)` → `FlushReport`) ; worker `lyxal_connect:connect.usage_flush` (une écriture par minute, dernière à l'arrêt) |
| `ConnectHealthCheck` | sonde : mode strict de la base, tables du module présentes (`CONNECT_TABLES`, `missing_tables`, sans `INFO FOR DB`, décision L41), résumé `fn::connect_health` (dont le catalogue de la release : « dégradé » si un paquet est refusé ou si l'enregistrement dure plus de 30 minutes ; avancement et catalogue réduit en information) ; `with_webhook_stats` (compteurs des webhooks reçus et des suppressions d'abonnements chez le fournisseur) |

Identifiants internes au crate (`credentials.rs`) : sans `Serialize`, `Debug` masqué, valeur
rangée en `SecretBytes` et jetons lus en `SecretString` (fiche d'un point d'arrivée :
`{ secret, key, verify_token }`, `SigningRecord`). Aucun `panic!` hors des essais, aucun
`tokio::spawn` hors des faux serveurs des essais ; appels HTTP par `lyxal_outbound` seulement
(points de jeton et de révocation, adresses fixes des définitions) ; cryptographie par
`lyxal_crypto` seulement (SHA-256, HMAC-SHA256 du jeton de l'exécutant, vérification des
signatures des webhooks par `verify_external_hmac_sha256`, `verify_external_hmac_sha1`,
`Ed25519PublicKey::verify` et `RsaPublicKey::verify_rs256`, réponses des poignées de main de Zoom et
de X par `sign_external_hmac_sha256` ; PKCE et assertions par `lyxal_outbound`).

## Essais

* SurrealQL : `python3 -I scripts/ci/test_lyxal_modules.py` — 34 fichiers (dont `tests/connectors/qonto.test.surql`, `pennylane.test.surql`,
  `shopify.test.surql` (PR B3), `tests/connectors/hubspot.test.surql`, `brevo.test.surql`, `whatsapp.test.surql` (PR B2) et `tests/connectors/github.test.surql`, `notion.test.surql`, `dropbox.test.surql` (PR B1) : fonctions propres des connecteurs, requêtes et réponses, erreurs, déclencheurs, et opérations déclarées représentatives ; `tests/compteurs.test.surql` (PR A6) : ajout par lots, cumul, totaux écartés, entrées refusées par le Core, lecture (totaux, ordre, filtres, pages), isolation des organisations, période bornée, droits (session système seulement pour l'écriture, `connect.audit.read` pour la lecture, écritures directes refusées), réglage de conservation, purge, lot renvoyé reconnu sans double compte (`replayed`), lots inscrits purgés après 7 jours et inaccessibles à une personne ;
  `tests/reprises.test.surql` (PR A5) : reprise ouverte par l'échec d'une suppression (une par
  abonnement), recul, réservation sous bail à génération et contexte de l'appel, essai en échec
  compté, réussite (ligne supprimée), abandon au dernier essai et à l'échéance (événement sans
  identifiant chez le fournisseur), jeton d'une connexion supprimée gardé (destruction et purge
  sans effet, renouvellement permis, état inchangé), connexion rendue à la fin des reprises puis
  détruite, garde échue (reprises abandonnées, destruction), sonde, droits (session système
  seulement, lecture par `connect.webhook.manage`, écritures directes refusées) ;
  `tests/webhooks_secret.test.surql` : origines du secret, adresse réaffichée (droit, compte,
  journal, écriture directe refusée), rotation (chevauchement borné, une à la fois, nouveau secret
  accepté en attente, bascule, abandon et fin réservés à la session système, ancien secret
  accepté puis détruit, rotation en attente abandonnée par la purge, étapes journalisées), secret
  reçu à la poignée de main (une fois, réservation levée, rotation refusée), secrets d'un point
  retiré détruits ensemble, incohérences des déclarations (HMAC paramétré, signatures
  asymétriques, jeton à préfixe, origine `handshake`, `body_format`) ;
  `tests/authentifications.test.surql` (PR A7, lots M1, M2 et M3 : signature des requêtes
  contrôlée à la publication, chemin et état de la clé de signature d'une application, fonctions
  de session système refusées aux autres, garde des écritures directes, clé détruite avant la
  suppression) : moyens du catalogue déclarés et
  contrôlés à la publication, jeton de session (appel de connexion exigé, hôtes, points OAuth
  refusés, création sous identité permise et refusée, parties inconnues, écriture directe
  refusée, contexte et gabarit du jeton rendus à Rust, moyen rendu pour la déconnexion) ;
  `tests/compte_service.test.surql` : moyen déclaré et contrôlé à la publication, création
  réservée à `connect.connection.manage`, compte et clé vérifiés par le Core, utilisateur
  incarné, portées inconnues, autres moyens refusés, compte fixé, écritures directes refusées par
  la garde, contexte rendu à Rust, portées manquantes refusées, suppression ;
  `tests/declarees.test.surql` : chaque liaison, corps, en-tête JSON, style de pagination et
  d'erreur des opérations déclarées, GraphQL (document, variables, `pageInfo`, `userErrors`,
  attente calculée par le coût), Unicode et bornes ; `tests/adresses.test.surql` : étiquettes
  d'adresse `config`, `app` et `token` vérifiées, gardées à part, fixées à la création (fonction
  et table), rendues avec chaque contexte, connexion d'application Microsoft (locataire absent ou
  refusé, essai par l'organisation), en-tête de la clé choisi par une connexion HTTP générique,
  OAuth 2.0 du connecteur HTTP générique (application propre : organisation, réglages et hôtes
  vérifiés, réglages fixés par la fonction et la table, une seule connexion, moyen effectif rendu
  à Rust, hôte refusé après la création, autorisation et retour, retrait par la session système,
  suppression avec la connexion, purge d'une application jamais servie) ; `tests/catalogue.test.surql` :
  enregistrement des paquets, rejeu, empreinte différente refusée, publication gardée, recherche
  des opérations, installation exigée, opérations et déclarations refusées ;
  `tests/declencheurs.test.surql` : abonnements d'interrogation (droits, état, portées,
  configuration, unicité, désactivation), intervalle modifié (prochaine passe recalculée,
  inchangée avant le premier passage, droits, autre organisation, journal, garde de la table),
  réservation à génération, premier passage silencieux,
  nouveautés rangées une fois et lot signalé sans corps, page suivante reprise, réservation au fur
  et à mesure (`since`), déduplication par horodatage (dont pages des plus récents aux plus anciens
  reprises à une autre exécution), éléments hors contrat, échecs repoussés, curseur repris, connexion inutilisable,
  sonde, désabonnement, suppression d'une connexion et contexte de suppression chez le
  fournisseur, écritures directes refusées ; et
  `tests/webhooks.test.surql` : points d'arrivée d'une connexion, d'une application et d'une
  organisation, configuration, routage, cycle de vie, secrets détruits ; et
  `tests/connectors/webhook.test.surql`) (dont `tests/hote.test.surql` :
  fonctions d'appui de l'hôte, tâches déclarées ; `tests/execution.test.surql` : essai d'une
  connexion, adresse choisie du connecteur HTTP générique, clé d'idempotence, « qui suis-je »,
  recherche plein texte, réservation libérée sans issue), dont `tests/connectors/<id>.test.surql`
  (un par connecteur : `test_echo`, `test_shop`, `http`, `google`, `microsoft`, `slack`, `stripe`) joués sous
  l'identité sans droits ; chaque fonction du module et des connecteurs est appelée. La ligne
  `-- connecteurs: <id>, …` installe les fonctions propres des paquets et définit
  `fn::test_connector_<id>()` (données du paquet telles que Rust les remet à la base).
* Rust : `cargo test -p lyxal_connect` — contrôle des paquets (paquets embarqués acceptés,
  empreinte, disposition, JSON fermé, déclarations, limites, liaisons) et des fichiers SurrealQL
  (refusés un par règle, mots-clés cachés acceptés), description de requête (adresse complète,
  en-têtes JSON ASCII), encodeurs, release enregistrée sans installation puis installée à
  l'activation, installation rejouable, publication plus récente, release plus ancienne gardée,
  publication refusée qui laisse les fonctions en place et n'entre pas au catalogue, fonctions
  retirées, opérations déclarées de bout en bout (en-tête `Link`, suite par une autre opération,
  en-tête JSON, formulaire en plusieurs parties, sortie binaire), exécutant sans droits, contrats typés de bout en bout ; jeton de session et gabarit du jeton (`tests/it/session.rs`, lot M1 : en-tête composé, une connexion puis jeton gardé, échéance, `401` puis nouvelle connexion, appels simultanés en une seule connexion, refus puis recul sans envoi, échecs classés, déconnexion à la suppression, parties contrôlées à la création) ; mesures et compteurs (`tests/it/usage.rs`, PR A6 : appels classés réussis, refusés et en échec, refus d'une connexion invisible mesuré mais non compté, mesures sans organisation ni connexion, cumul écrit en un lot puis ajouté, dernière écriture du worker à l'arrêt puis de l'hôte après le drainage, lot gardé après une panne de transport et écrit une seule fois, lot renvoyé reconnu (`replayed`) ; service injoignable (nom introuvable, connexion impossible) compté refusé, sans octet ; essais unitaires des séries, des classes et des bornes du cumul dans `src/usage.rs`) ; contre un faux serveur
  d'autorisation (`tests/it/oauth.rs`) : parcours complet avec PKCE et jetons en
  `managed_token`, témoin absent, `state` rejoué, refus de l'utilisateur, autre compte à la
  réautorisation (secret inchangé), deux renouvellements simultanés (un seul appel au
  fournisseur), `invalid_grant` → `reauth_required`, jeton proche de l'échéance renouvelé avant
  usage, échange long (réservation prolongée, toujours tenue), réservation échue (écriture
  refusée, secret inchangé), connexion révoquée, supprimée ou à réautoriser (jeton jamais servi),
  renouvellement terminé ailleurs constaté sans attente, jeton remplacé pendant son
  renouvellement (ni succès ni échec, réservation libérée), connexion par jeton, révocation et
  suppression (secret détruit ; destruction en échec rejouée puis reprise par la purge), sonde
  (mode strict, connexion abandonnée) ; exécution contre un faux fournisseur
  (`tests/it/execute.rs`, `tests/it/provider.rs`) : essai et activation d'une connexion par clé,
  version et empreintes, pagination et reprise à la page rendue, écriture idempotente reprise
  avec la même clé, écriture sans clé jamais rejouée (`outcome_unknown`), débit rendu par le
  connecteur repris pour une lecture seulement, jeton refusé renouvelé une fois, description
  refusée et adresse interne refusée sans envoi, hôte retiré des réglages, message Gmail fabriqué
  par l'encodeur, portée manquante, compte d'une autorisation Google par « qui suis-je » ;
  adresses paramétrées et GraphQL (`tests/it/addresses.rs`) : boutique appelée à son hôte, pages
  GraphQL par `pageInfo`, débit calculé par le coût repris, `userErrors` d'une mutation jamais
  rejouée, autorisation OAuth aux adresses de la boutique et révocation à l'adresse remplie par
  l'étiquette rendue par le point de jeton, boutique hors règle refusée, connexion d'application
  Microsoft au point de jeton de son locataire essayée et activée (compte = locataire), locataire
  absent refusé, en-tête de la clé choisi par une connexion HTTP générique, OAuth 2.0 du
  connecteur HTTP générique (connexion d'application : jeton à l'adresse saisie, hôte épinglé,
  point de jeton résolu vers un réseau interne refusé sans envoi ; autorisation par code à
  l'adresse saisie, compte au pointeur, seconde autorisation avec la même application refusée,
  révocation à l'adresse saisie ; application et secret client supprimés avec la connexion) ; **cas
  enregistrés** de chaque opération des connecteurs de la V1 et de `test_shop` (`tests/fixtures/recorded/<id>/<opération>.json` :
  entrées, requête HTTP attendue après application du secret, réponse servie, sortie ou erreur
  attendue ; recherche de motifs de vrais jetons) ; mesure des allers-retours (ignorée par défaut) ;
  webhooks (`tests/it/webhook.rs`) : webhook générique signé, doublon, signature fausse,
  horodatage trop vieux, corps changé, signature absente, corps illisible, taille annoncée et lue
  au-delà du réglage, adresse inconnue et retirée (même `404`), secret détruit au retrait ; secret
  saisi exigé ou refusé ; défi de Slack signé, routage par `team_id`, espace inconnu ; canal
  Google (création, message `sync`, changement et en-têtes gardés, jeton faux, renouvellement qui
  recrée le canal et arrête l'ancien, retrait) ; abonnement Microsoft (poignée de main, lot,
  `clientState` faux dans un élément, cycle de vie, renouvellement, recréation après `404`) ; point
  Stripe créé par l'API (secret rendu une fois, jamais en base en clair, signature `v1`, refus du
  fournisseur, point manuel, retrait) ; débit par IP ; points d'arrivée de la PR A4
  (`tests/it/webhook_secret.rs`) : adresse réaffichée et journalisée, rotation d'un point manuel
  (secret saisi refusé, deux secrets acceptés pendant le chevauchement, seconde rotation refusée,
  ancien refusé puis détruit par la purge, toutes les fiches détruites au retrait), canal Google
  recréé avec le nouveau jeton (échec du fournisseur abandonné, nouveau secret détruit, ancien
  canal gardé et reçu pendant le chevauchement, jamais renouvelé, arrêté à sa fin avant la
  destruction de l'ancien jeton), point Stripe recréé pour un nouveau secret (ancien point gardé et
  reçu avec l'ancien secret pendant le chevauchement, suppression refusée comptée puis reprise à la
  purge suivante, ancien secret détruit ensuite), retrait pendant le chevauchement qui supprime
  l'ancien et le nouveau point, poignées de main
  `GET` (Meta, Dropbox, X ; `GET` d'un autre point : `404`) et `POST` (Zoom, secret d'Asana et de
  Notion reçus une fois, jamais en base), Ed25519, RS256, Twilio (formulaire et adresse signée),
  abonnements GitHub, Brevo, Shopify et Qonto chez le faux fournisseur ; interrogation (`tests/it/polling.rs`) :
  premier passage silencieux puis nouveautés signalées une fois, curseur gardé, pagination suivie
  et curseur gardé en fin de passe, curseur refusé repris neuf (événement), passe en échec et
  réponse hors contrat comptées, deux nœuds en même temps (une seule passe), génération dépassée
  refusée, déduplication par horodatage de pages des plus récents aux plus anciens au-delà du
  plafond de pages (repère fixe, maximum promu à la fin), réservation de chaque abonnement juste
  avant sa passe, historique Gmail (`historyId`, `404` repris), courrier Microsoft par requête
  delta (pages par `@odata.nextLink`, lien delta appelé tel quel, retrait signalé, `410` repris),
  OneDrive depuis `token=latest`, événements Stripe depuis le plus grand `created` (deux pages,
  même seconde écartée), changements de Drive depuis le jeton de départ (`404` repris), intervalle
  modifié suivi par la passe, suppression d'une connexion qui arrête
  d'abord le canal Google (jeton encore en place, échec journalisé, compté et repris par la purge
  avec le jeton gardé, puis connexion finie) et supprime l'abonnement Microsoft ; reprises
  (`tests/it/cleanup.rs`) : connexion supprimée au jeton gardé (aucune révocation, secret de
  signature détruit, suppression rejouée sans effet, purge en échec puis réussie, révocation et
  destruction dans la même purge), point retiré repris avec le jeton de la connexion, deux purges
  en même temps (un seul essai), abandon à l'échéance (événement) ; compte de service (`tests/it/service_account.rs`) : clé rangée dans le
  coffre-fort seulement, assertion RS256 vérifiée par le faux point de jeton (émetteur, `kid`,
  utilisateur incarné, portées, audience déclarée, une heure ; jamais le `token_uri` du fichier),
  activation par « qui suis-je », jeton gardé puis redemandé après un `401`, portée manquante
  refusée sans échange, sans délégation (aucun `sub`), clés mal formées refusées sans rien écrire,
  délégation refusée (`CONNECT_SCOPE_MISSING`) et clé retirée (`CONNECT_REMOTE_AUTH_FAILED`), clé
  détruite à la suppression.
* Hôte : `apps/lyxal-server/tests/connect_http.rs` (routes, cookie, redirection, base stricte,
  planifications, sonde, connecteurs de la V1 au catalogue sans installation, connexion par jeton
  activée par son essai, route d'essai, connexion d'application Microsoft (`client_credentials`)
  créée sans identifiant propre, essayée au point de jeton de son locataire et activée, clé de signature d'une application remise par sa route (clé illisible et appel sans session refusés, clé jamais rendue) puis détruite avec l'application par la route de suppression, compte de service Google créé par la route (clé mal formée refusée, assertion échangée, activé par « qui suis-je »), publication à chaud d'un paquet : droit exigé, version
  installée, fichier refusé avec sa règle, son fichier et sa ligne ; webhooks : point d'arrivée par la route, message signé, doublon, signature fausse
  et expirée, taille dépassée, adresse inconnue et retirée, défi de Slack, abonnement Microsoft et
  sa poignée de main, adresse réaffichée (session exigée), rotation par la route (deux secrets
  acceptés, seconde rotation `409`), `GET` sans poignée de main (`404`) ; déclencheurs par interrogation : abonnement, première passe lancée,
  doublon `409`, déclencheur inconnu, liste, intervalle modifié par `PATCH`, désabonnement,
  abonnements supprimés avec leur connexion).
* CI : `python3 -I scripts/ci/check_connectors.py` ; générateur : `python3 -I scripts/connect/tests/test_generate.py`.
