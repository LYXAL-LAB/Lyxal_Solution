# Checklist de mise en production — `lyxal-groupware`

- [ ] binaire construit du **même commit** que `lyxal-server` (même socle, mêmes releases) ;
- [ ] même base que `lyxal-server` (`database.endpoint`, `namespace`, `database`) ;
- [ ] identifiants SurrealDB fournis par `LYXAL_GROUPWARE__DATABASE__USERNAME` et
      `LYXAL_GROUPWARE__DATABASE__PASSWORD` (aucun dans les TOML) ; compte non-root ;
- [ ] **places des sessions des personnes** : une par connexion IMAP, POP3, ManageSieve et de dépôt ouverte, plus
      les requêtes DAV et JMAP en cours ;
      `database.person_connections` × `database.person_sessions` (32 × 200 = 6 400 par défaut)
      au moins un quart au-dessus du nombre attendu par nœud. L'hôte tient lui-même la limite de
      SurrealDB : 256 sessions par connexion WebSocket (`SURREAL_WEBSOCKET_MAX_ATTACHED_SESSIONS`,
      celle de la connexion comprise), à laisser à sa valeur ; si elle est abaissée, abaisser
      `person_sessions` d'autant. Supervision : `/health`, composant `person_sessions` « dégradé »
      à 80 % des places ou après un refus ; `/metrics`, `person_sessions` ;
- [ ] serveur SurrealDB : descripteurs de fichiers ouverts (`ulimit -n`) au-dessus de la somme,
      pour tous les nœuds, de `connections` + `person_connections` ; si `SURREAL_MEMORY_THRESHOLD`
      est posé, la base ferme ses connexions quand sa mémoire le dépasse. Lu dans le code de
      SurrealDB 3.3.4 : aucune limite au nombre de connexions WebSocket ; 1 048 576 requêtes à la
      fois par serveur (`SURREAL_NET_MAX_CONCURRENT_REQUESTS`) ; les plafonds de 16 384 sessions ne
      valent que pour HTTP et gRPC, que les hôtes n'emploient pas ;
- [ ] serveur SurrealDB démarré avec `SURREAL_WEBSOCKET_RESPONSE_CHANNEL_SIZE=15000`. Par défaut, il ferme une
      connexion dès que 100 notifications `LIVE` y attendent : un seul `STORE` IMAP de 500 messages coupe
      alors la connexion fixe de l'hôte, qui porte aussi ses baux. La base elle-même en garde 15 000 au plus ;
- [ ] clé maîtresse du coffre-fort fournie par `LYXAL_GROUPWARE__SECRETS__MASTER_KEY` avec
      `secrets.master_key_id` : **la même que `LYXAL__SECRETS__MASTER_KEY` de `lyxal-server`**
      (aucune dans les TOML) ; sauvegarde de la clé selon les procédures de `lyxal_secrets`
      (clé perdue : courrier illisible) ; pendant une rotation, l'ancienne clé fournie des deux
      côtés ; sans clé, l'hôte refuse de démarrer dès qu'un bucket chiffré existe
      (`GROUPWARE_MASTER_KEY_MISSING`) ;
- [ ] sections `[secrets]` et `[storage]` identiques à celles de `lyxal-server` (code commun
      `lyxal_host::services`, préfixes `LYXAL__` et `LYXAL_GROUPWARE__`) ;
- [ ] supports de stockage identiques à ceux de `lyxal-server` (`storage.disk.root` sur un
      dossier partagé, ou mêmes supports S3 nommés, clé secrète par l'environnement) ;
      `mail.storage_backend` choisi avant le premier message (fixé à la création du bucket
      `lyxal-mail` de chaque organisation) ; antivirus déclaré comme dans `lyxal-server` ;
- [ ] **`lyxal-server` en service sur la même base** (exigence d'exploitation) : ses tâches
      `storage.cleanup` et `secrets.maintenance` retirent les octets des messages effacés et
      rescellent les clés des fichiers ; sans nœud `lyxal_server` vivant depuis plus de
      10 minutes, la sonde de `lyxal_mail` passe à « dégradé » (« aucun nœud lyxal_server
      vivant… ») : alerte de supervision sur ce message ;
- [ ] `/health` : `lyxal_mail`, `lyxal_secrets` et `lyxal_storage` sans « dégradé » (clé
      maîtresse, supports et `lyxal-server` présents) ; tâche `mail.maintenance` exécutée
      (journal de `lyxal_scheduler`) ;
- [ ] `LYXAL_ENV=production` ; journal JSON ; `observability.log_client_ip = "network"` ;
- [ ] port HTTP de santé lié à une adresse interne (`127.0.0.1:8090` par défaut) ; `/live`,
      `/ready`, `/health`, `/metrics` supervisés ;
- [ ] écoutes de courrier déclarées une à une ; pare-feu ouvert pour les seuls ports déclarés ;
      port du protocole pas encore écrit (ManageSieve, 4190) fermé sur Internet ;
- [ ] réception SMTP (port 25) : `smtp.hostname` renseigné (nom du MX du domaine, égal au DNS
      inverse de l'adresse publique) ; `smtp.authserv_id` renseigné, **le même sur tous les
      nœuds** (nom de l'installation, par exemple le domaine principal) ; enregistrement MX publié ; hébergeur qui laisse passer le
      port 25 entrant ; écoute `smtp` en `starttls` avec un certificat couvrant `hostname` ;
      envoi d'essai vers une adresse inconnue (`550 5.1.1`) et vers un domaine extérieur
      (`550 5.7.1`, aucun relais) ;
- [ ] résolveur DNS : résolveur récursif local recommandé (`[dns] servers`), ou
      `/etc/resolv.conf` lisible ; `/health` sans « DNS en panne » ;
- [ ] publication DNS du courrier (`[dns.publish]`, active par défaut) : valeurs identiques sur
      tous les nœuds (`mx_hosts` nommés s'il y a plusieurs MX ; `spf` **obligatoire** avec un
      relais sortant, démarrage refusé sinon : nom SPF publié par le fournisseur du relais, jamais
      le nom de connexion `outbound.relay.host`, souvent sans politique SPF et donc `permerror` ;
      vérifier que `include:` vise un nom qui a bien un enregistrement `v=spf1`) ; zone du domaine rattachée à `lyxal_infra` dans `lyxal-server`, en `managed`,
      organisation du domaine dans `tenants` ; compte de service du courrier (s'il n'agit pas par
      la session système) avec `mail.worker` et `infra.records.declare` ; sinon MX, SPF, DMARC et
      DKIM publiés à la main (`fn::mail_dkim_key_list`), et pour les agendas et les contacts servis,
      les SRV et TXT de découverte (README, §4 duodecies) ; état lu dans `mail_domain_dns`
      (`refused` : code `INFRA_*` du refus) ;
- [ ] **envoi depuis une Instance Scaleway** (port 25 sortant) : bloqué par défaut par le groupe de
      sécurité ; procédure humaine, **jamais faite par Lyxal** (l'API ne permet pas de la
      faire) : faire vérifier l'identité du compte Scaleway (console, « Organization »,
      vérification d'identité), puis dans la console « Instances » → « Security groups » →
      groupe de sécurité du serveur → cocher **« Enable SMTP »** (ports 25, 465 et 587 sortants)
      ; contrôle : `fn::infra_server_list({ smtp_blocked: true })` ne liste plus le serveur au
      prochain inventaire de `lyxal_infra` (15 minutes au plus) ; adresse sortante du nœud
      déclarée nœud du courrier (`fn::infra_ip_update({ ip, mail_host: true })`) : la sonde de
      `lyxal_infra` (`/health` de `lyxal-server`) passe « dégradé » tant que le serveur reste
      bloqué ;
- [ ] **nom du serveur et DNS inverse** publiés par `lyxal_infra` (administrateur, owner
      `manual`) : `A` (et `AAAA`) de `smtp.hostname` vers chaque adresse publique du nœud par
      `fn::infra_records_declare` (zone rattachée en `managed`), puis le nom inverse (PTR) de
      chaque adresse sortante égal à `smtp.hostname` par `fn::infra_ip_reverse_declare`
      (adresse inventoriée, IPv6 en forme compressée) ; `fn::infra_ip_list` : état `published`
      (`waiting_forward` : l'`A` / `AAAA` ne résout pas encore vers l'adresse ; `conflict` : un
      nom inverse réglé à la main, à lever par `fn::infra_ip_conflict_resolve`) ; sans
      `lyxal_infra`, régler le nom inverse à la main dans la console de l'hébergeur ;
- [ ] politique DMARC : `smtp.dmarc_enforce = false` pendant la mise en service si des listes de
      diffusion légitimes sont attendues (aucune vérification ARC avant le lot 7), puis `true` ;
- [ ] antivirus (`[storage.antivirus]`) joignable : sinon chaque message reçu est refusé
      temporairement (`451 4.3.0`) et la sonde de `lyxal_mail` est « dégradé » ;
- [ ] limites SMTP (`[smtp]` : taille, destinataires, messages par session et par réseau,
      erreurs, délais) ajustées au trafic ; supervision des refus et des bannissements
      (`/metrics`, `mail.smtp`) ;
- [ ] ports inférieurs à 1024 ouverts par la capacité `CAP_NET_BIND_SERVICE` (systemd :
      `AmbientCapabilities=CAP_NET_BIND_SERVICE`, ou conteneur), le programme tournant sous un
      compte sans droits ;
- [ ] limites (`[limits]`) ajustées au trafic attendu ; plusieurs nœuds : limites par réseau
      multipliées par le nombre de nœuds ;
- [ ] `limits.drain_seconds` inférieur au délai d'arrêt laissé par le superviseur (systemd
      `TimeoutStopSec`, conteneur `stop_grace_period`) ;
- [ ] arrêt `SIGTERM` testé (drainage des connexions) ;
- [ ] certificats TLS déclarés dans `[tls]` (défaut et noms servis) ; fichier de clé en mode
      0600 ou 0400, propriété du compte du service (sinon refus au démarrage) ; renouvellement
      (certbot) vérifié : nouveau certificat servi en moins de `tls.reload_interval_seconds`,
      `/health` sans « dégradé » ; contrôle par `openssl s_client` (TLS implicite et STARTTLS) ;
- [ ] derrière un répartiteur de charge : `proxy_networks` des écoutes limité à ses seules
      adresses, répartiteur réglé pour envoyer l'en-tête PROXY (v1 ou v2) en mode TCP ;
- [ ] **IMAP** (lot 8) : écoute `imaps` sur le port **993** en `tls = "implicit"` (et, si voulu,
      `imap` sur 143 en `starttls` ; `none` refusé) ; certificat **reconnu** (autorité publique,
      Let's Encrypt par exemple) couvrant le nom saisi dans les logiciels (`imap.<domaine>` ou le
      nom du MX) : Outlook et Mail d'iOS refusent un certificat auto-signé ou demandent une
      confirmation ; clé applicative fournie (`LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY`, la même
      que `lyxal-server`), sinon démarrage refusé (`GROUPWARE_APPLICATION_KEY_MISSING`) ;
      `[imap]` relu (connexions par compte, cadence, délais, veille, bornes de la recherche :
      `search_content_max_messages`, `search_content_max_bytes` ; du tri et des fils :
      `sort_max_messages`, `thread_max_messages`, mémoire réservée sur le budget du nœud) ; worker
      `lyxal_mail:mail.changes` « en service » dans `/health` (« dégradé » : requête `LIVE`
      inactive depuis plus d'une minute, veilles relues toutes les 30 s) ;
- [ ] **répartiteur devant IMAP** : mode TCP, en-tête PROXY envoyé (`proxy_networks` réduit à ses
      adresses), **délai d'inactivité supérieur à `imap.idle_keepalive_seconds`** (120 s par
      défaut ; sinon la veille `IDLE` est coupée) et au moins égal à
      `imap.authenticated_timeout_seconds` (30 min) pour les connexions qui ne veillent pas ;
- [ ] **essais réels IMAP** avant d'annoncer le service (moyens du CTO, décision P11 ; résultats
      notés dans `crates/lyxal_mail/README.md`) :
  1. certificat : `openssl s_client -connect <nom>:993 -servername <nom>` → chaîne complète et
     vérifiée (`Verify return code: 0`), `* OK [CAPABILITY IMAP4rev2 …]` ;
     `openssl s_client -starttls imap -connect <nom>:143` pour l'écoute 143 ;
  2. compte : un membre crée dans `lyxal-server` un **mot de passe d'application** avec
     `mail.mailbox.access` (et `mail.send` pour le dépôt 587/465) ; identifiant = son adresse ;
  3. **Thunderbird** (dernière version, Windows ou Linux) : serveurs saisis à la main (IMAP 993
     SSL/TLS, « mot de passe normal » ; SMTP 465 ou 587) ; lire, marquer lu et important,
     déplacer, supprimer, vider la corbeille, chercher sur le serveur (expéditeur, sujet ; texte
     d'un petit dossier ; `NO [LIMIT]` sur une grande boîte rendu proprement), laisser en veille
     une nuit : nouveau courrier en quelques secondes, aucun message en double ni perdu ;
  4. **Apple Mail** (macOS) et **Mail d'iOS** : idem ; dossiers « Envoyés », « Brouillons »,
     « Corbeille », « Indésirables », « Archives » reconnus par leur rôle ; brouillons et envoyés
     déposés par `APPEND` ;
  5. **Outlook classique** (Windows) et **nouvel Outlook** (ce dernier et Outlook pour mobile se
     connectent par les serveurs de Microsoft : le port 993 doit être joignable depuis Internet) ;
     dossiers créés par Outlook reconnus ; `LITERAL-` sans gêne ;
  6. **Thunderbird pour Android** (ex-K-9) et **Gmail** (compte IMAP) : coupures de réseau,
     reprise rapide, veille tenue derrière le réseau mobile ;
  7. deux logiciels sur la même boîte : marquer lu sur l'un, effacer sur l'autre → état égal sur
     les deux en une seconde ; boîte de 100 000 messages importée : première synchronisation de
     Thunderbird chronométrée ;
  8. derrière le répartiteur : adresse réelle du client dans le journal des connexions de
     `lyxal_auth` ;
  9. `/metrics` (`mail.imap`) relevé : aucun `unexpected_codes`, aucun `conflicts_refused` ;
- [ ] **POP3** (sous-lot 9e), seulement si des utilisateurs en ont besoin (IMAP le remplace pour
      tout logiciel récent) : écoute `pop3s` sur le port **995** en `tls = "implicit"` (et, si
      voulu, `pop3` sur 110 en `starttls` ; `none` refusé) ; même certificat reconnu qu'IMAP ;
      clé applicative fournie (sinon `GROUPWARE_APPLICATION_KEY_MISSING`) ; `[pop3]` relu
      (`max_messages` : les plus anciens messages seuls au-delà ; `mark_seen` ;
      `max_connections_per_account`) ; répartiteur en mode TCP avec en-tête PROXY et délai
      d'inactivité d'au moins 10 minutes ; les utilisateurs sont prévenus que POP3 ne voit que la
      boîte de réception et que « supprimer du serveur » efface aussi pour IMAP et le webmail ;
- [ ] **essais réels POP3** avant d'annoncer le service (moyens du CTO, décision P11 ; résultats
      notés dans `crates/lyxal_mail/README.md`) :
  1. certificat : `openssl s_client -connect <nom>:995 -servername <nom>` → chaîne vérifiée,
     `+OK POP3 server ready.` ; `openssl s_client -starttls pop3 -connect <nom>:110` ;
  2. **Thunderbird** et **Outlook classique** en POP3 (995, « mot de passe normal ») : relève,
     « laisser sur le serveur » puis suppression après N jours (`UIDL` stable : aucun message
     relevé deux fois), suppression à la relève ;
  3. **fetchmail** ou **getmail** (relève automatique) : boîte de plusieurs milliers de
     messages, message de 25 Mio, relève interrompue puis reprise sans perte ni double ;
  4. même boîte ouverte en IMAP pendant la relève : messages effacés par POP3 disparus d'IMAP
     après `QUIT` seulement ;
  5. `/metrics` (`mail.pop3`) relevé : aucun `unexpected_codes`, aucun `conflicts_refused`,
     `mailboxes_truncated` à 0 (sinon, revoir `pop3.max_messages`) ;
- [ ] licences contrôlées (`cargo deny check licenses`, `scripts/ci/check_agpl_isolation.py`) ;
      offre du code source (AGPL, article 13) tranchée par le CTO.
