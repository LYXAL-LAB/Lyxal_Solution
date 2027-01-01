# `lyxal-groupware` — Hôte du courrier, des agendas et des contacts

Second binaire hôte de Lyxal OS (nom d'hôte fixe `lyxal_groupware`, égal à l'`id` de son
`manifest.toml`), à côté de `lyxal-server` sur la **même base** (`.agents/AGENTS.md` §5.8.5,
décision P3 du programme courrier). Il installe ou retrouve le socle, installe ses modules, se
déclare dans `runtime_node`, élit son propre chef des événements et ouvre les ports de courrier
configurés, chacun supervisé par le runtime.

Version `0.1.0` (régime pré-production, `.agents/AGENTS.md` §0). **Licence `AGPL-3.0-only`** :
seul binaire de Lyxal OS qui lie des crates AGPL (`lyxal_mail`) et porte du code de Stalwart
(provenance : [`SOURCES.md`](SOURCES.md)). Aucun paquet sous licence permissive ne dépend de lui
(contrôle `scripts/ci/check_agpl_isolation.py`).

**État : lots 3 (hôte et socle réseau), 4 (socle courrier), 5 (réception SMTP) et 6 (envoi)
du programme courrier réalisés : réception du port 25 avec avis reçus sur les adresses de
retour, règle contre la rétrodiffusion et transfert des alias vers l'extérieur (§4 bis), dépôt
authentifié des ports 587 et 465 (§4 ter), envoi vers Internet (§4 quater) ; lot 8 (IMAP des
ports 143 et 993, §4 quinquies) ; lot 9 (index plein texte, tri et fils, POP3 des ports 110 et
995, §4 sexies ; conformité `imaptest` et clients POP3 indépendants) ; lot 10 (filtres Sieve à
la réception, section `[sieve]` ; ManageSieve du port 4190, §4 septies ; conformité avec les
clients ManageSieve `sievelib` et `sieve-connect`) ; lot 7 (transport sûr et rapports) :
rapports DMARC et TLS reçus sur les adresses de rapport des domaines (section `[reports]`, §4
bis), MTA-STS à l'envoi, politique de nos domaines servie sur l'écoute `[mta_sts]` et collecte
des résultats TLS de l'envoi (§4 octies), rapports DMARC et TLS émis (tâche `mail.report_send`,
`[reports] organization`, `contact`, `from`, mesures `mail.reports_sent`, §4 nonies), ARC à la
réception et sur les transferts (aucun réglage, `smtp.authserv_id`), DANE à l'envoi (`[dns]
dnssec`, `trusted_ad_servers`, `[outbound] dane`, sonde DNSSEC, §4 decies), `REQUIRETLS` et
`TLS-Required: No` (aucun réglage, §4 undecies).** L'hôte porte les services du courrier (réception SMTP, dépôt d'un message
chiffré au repos, lecture, maintenance exécutée par `lyxal_scheduler`) et les modules dont ils ont
besoin (coffre-fort, stockage, planificateur, §2). Les écoutes `smtp` sont servies par la
réception SMTP de `lyxal_mail` (§4 bis), les écoutes `submission` par son dépôt authentifié
(§4 ter), les écoutes `imap` et `pop3` par ses sessions IMAP et POP3 (§4 quinquies, §4 sexies), les
écoutes `managesieve` par sa session ManageSieve (§4 septies). Une écoute dont le service n'est
pas construit sur le nœud arrête le démarrage (erreur de configuration). L'hôte offre aux
protocoles le TLS implicite, la mise à niveau STARTTLS, le PROXY protocol, des certificats
rechargés à chaud, les limites, le budget mémoire et la liste de blocage de l'installation. Feuille de
route : [`ROADMAP.md`](ROADMAP.md).

Le démarrage commun aux hôtes (configuration en couches, base et refus de l'accès anonyme,
socle sous bail, modules embarqués, santé, journal, arrêt) vient de
[`lyxal_host`](../../crates/lyxal_host/README.md) ; le contrat des sessions, les limites et le
budget mémoire de [`lyxal_mail::net`](../../crates/lyxal_mail/README.md).

---

## 1. Démarrage

1. Configuration (`config/default.toml`, `config/<LYXAL_ENV>.toml`, variables
   `LYXAL_GROUPWARE__*`), validée en entier ; journal.
2. Base : `connect_database` (pool de `database.connections` connexions sous la session
   système, chacune sondée ; même refus d'une base ouverte aux invités que `lyxal-server`).
3. **Liaison de tous les ports avant toute installation** : chaque adresse de chaque écoute,
   puis le port HTTP. Un port indisponible arrête le démarrage (`GROUPWARE_BIND_FAILED`) :
   rien n'est installé. Puis chargement des certificats (§5) : un certificat illisible ou
   invalide arrête aussi le démarrage (`GROUPWARE_TLS_CERTIFICATE_INVALID`).
4. Runtime de l'hôte `lyxal_groupware` (nœud tiré au sort) : socle sous bail
   (`lyxal_core`, `lyxal_error`, schéma du runtime ; même empreinte que `lyxal-server` quand les
   deux binaires viennent du même commit), définitions `GROUPWARE_*` ; moteur d'événements de
   l'hôte (bail `event_stream_lease:lyxal_groupware` ; abonnements : échecs d'envoi des invitations) ; sonde du socle ;
   services des modules hébergés (§2) : trousseau maître du coffre-fort et sa sonde, supports et
   antivirus du stockage et sa sonde, planificateur élu et sa sonde, handler de la tâche
   `mail.maintenance`, services du courrier ; workers des écoutes, worker `mail.tls_reload` et
   sonde de `lyxal_mail` (service du courrier, puis écoutes) ; `install_packages` ; **sans clé
   maîtresse du coffre-fort, refus de démarrer si un bucket chiffré existe dans la base**
   (`fn::storage_encrypted_bucket_exists`, `GROUPWARE_MASTER_KEY_MISSING` : rien n'est démarré,
   les ports liés sont refermés) ; seed de l'hôte (tâches `mail.maintenance`, `calendar.maintenance` et `contacts.maintenance`, leurs permissions),
   planification de la tâche si elle est absente, un exécuteur par file du planificateur ;
   `start_all`.
5. Port HTTP de santé ; attente de SIGINT ou SIGTERM.

Arrêt : santé « stopping » (`/ready` répond `503`, le répartiteur retire le nœud), puis
`stop_all` : chaque écoute cesse d'accepter, referme ses sockets, prévient ses sessions (jeton
`shutdown`), les attend au plus `limits.drain_seconds`, puis abandonne les restantes (connexion
fermée) ; modules arrêtés, nœud retiré de `runtime_node` ; enfin le port HTTP est drainé.

## 2. Modules hébergés

`build.rs` embarque (`lyxal_host::build::embed_modules`) : `lyxal_core`, `lyxal_error`,
`lyxal_event`, `lyxal_auth`, `lyxal_secrets`, `lyxal_storage`, `lyxal_scheduler`, `lyxal_infra`,
`lyxal_i18n`, `lyxal_mail`, `lyxal_contacts` et `lyxal_calendar` (chaque module ajouté aux dépendances de `lyxal_mail` ou dont il a besoin est hébergé dans le
même lot, décision M13 ; les autres modules arrivent avec le premier lot qui s'en sert).
Ceux qui ont une implémentation `LyxalModule` sont portés par elle, les autres par
un `ManifestModule` ; aucun hook `install` n'écrit. `lyxal_infra` (licence permissive, dépendance
de manifeste de `lyxal_mail`, décision I13) n'apporte que ses fichiers SurrealQL : le contrat
public de la publication DNS appelé par le courrier ; aucun code Rust de `lyxal_infra` n'est lié,
aucun de ses handlers n'est inscrit (ses tâches ne sont réservées que par `lyxal-server`, qui en
crée les planifications à chaque démarrage, même si cet hôte a installé la release le premier). Un module installé par `lyxal-server` est
trouvé installé (aucun hook `install` rejoué) ; `lyxal_mail` n'est installé que par cet hôte et
apparaît dans `ReconciliationPlan::foreign_modules` de `lyxal-server`.

Services (`src/services.rs`, rendus par `runtime::start` dans `Started::services`) :

| Module | Ce que l'hôte en fait |
| :--- | :--- |
| `lyxal_secrets` | Trousseau maître (clé active et, pendant une rotation, l'ancienne), clés « fichiers » des organisations (`FileKeys`, sans cache), sonde `SecretsHealthCheck` ; la maintenance du coffre-fort (rotation, rescellement) reste exécutée par `lyxal-server` |
| `lyxal_storage` | Supports (disque `default`, S3 nommés) et antivirus, service de stockage sur la session système avec les clés de fichiers, sonde `StorageHealthCheck` (fichier témoin sur chaque support) ; le nettoyage (octets des fichiers supprimés, rescellement) reste exécuté par `lyxal-server` |
| `lyxal_scheduler` | Planificateur élu pour toute la base (bail `leader` du runtime, partagé avec `lyxal-server`), un exécuteur par file, sonde ; registre des handlers avec celui de `mail.maintenance` : seul un nœud de cet hôte réserve cette tâche ; les tâches `handler` de `lyxal-server` ne sont jamais réservées ici |
| `lyxal_infra` | Fichiers SurrealQL seulement (`ManifestModule`) : `fn::infra_records_*` appelées par `fn::mail_dns_declare` et `fn::mail_dns_sync` |
| `lyxal_i18n` | Langue et textes des invitations envoyées par courrier |
| `lyxal_calendar` | Service DAV des agendas (§4 duodecies), worker des invitations `lyxal_calendar:calendar.scheduling` (collègues, et courrier par la file d'envoi), worker des rappels `lyxal_calendar:calendar.reminders` (avec `crypto.application_key`, la même que `lyxal-server`), abonnements `mail.submission.failed` et `.bounced` (échecs) et `mail.message.received` (invitations et réponses reçues), clés « fichiers », `CalendarMaintenance` (tâche `calendar.maintenance`, toutes les 10 minutes, chevauchement `skip`) |
| `lyxal_contacts` | Service DAV des contacts (§4 duodecies), clés « fichiers », `ContactsMaintenance` (tâche `contacts.maintenance`, toutes les 10 minutes, chevauchement `skip`) |
| `lyxal_mail` | `MailIngest` (dépôt, bucket chiffré `lyxal-mail` de chaque organisation créé sur le support `mail.storage_backend`, sans événements `storage.object.*` : `emit_events` faux, décision S14), `MailContent` (lecture), `MailMaintenance` (tâche `mail.maintenance`, toutes les 10 minutes, chevauchement `skip`), `MailHealthCheck` avec l'hôte requis `lyxal_server` (`RequiredHost`, §9), composée avec la sonde des écoutes |

**Chiffrement obligatoire (décision M1).** Sans clé maîtresse du coffre-fort ou sans support de
stockage, l'hôte démarre sur une base sans bucket chiffré : la sonde de `lyxal_mail` est
« dégradée » (`MAIL_CONTENT_UNAVAILABLE`) et tout dépôt est refusé, à réessayer ; aucun message
n'est jamais rangé en clair. Dès qu'un bucket chiffré existe (le premier dépôt d'une organisation
en crée un), l'hôte refuse de démarrer sans clé maîtresse (`GROUPWARE_MASTER_KEY_MISSING`) :
les messages déjà rangés ne pourraient être ni lus ni complétés.

## 3. Configuration

Fichiers `config/{default,development,production}.toml`, choisis par `LYXAL_ENV`, puis variables
`LYXAL_GROUPWARE__<SECTION>__<CLÉ>` (décision G5 : un réglage de `lyxal-server`, préfixe
`LYXAL__`, ne s'applique jamais ici). Clés inconnues refusées partout. Identifiants de la base
par `LYXAL_GROUPWARE__DATABASE__USERNAME` et `LYXAL_GROUPWARE__DATABASE__PASSWORD` seulement ;
clés maîtresses du coffre-fort, clé applicative et clé secrète d'un support S3 aussi (une valeur dans un fichier
arrête le démarrage, sans être écrite au journal).

| Section | Réglages |
| :--- | :--- |
| `application` | `name`, `environment` |
| `http` | `bind` (port de santé, `127.0.0.1:8090` par défaut : les routes ne demandent aucun jeton), `graceful_shutdown_seconds`, `tls` (`false` par défaut ; `true` : TLS avec les certificats de `[tls]`, ALPN `h2` et `http/1.1`), `proxy_networks` (en-tête PROXY exigé depuis ces réseaux, §5.3) |
| `database` | `endpoint`, `namespace`, `database`, `connect_timeout_seconds` (même base que `lyxal-server`), `connections` (connexions de la session système : par défaut le nombre de cœurs, 16 au plus ; `0` refusé), `person_connections` (32) et `person_sessions` (200, 255 au plus) : connexions des sessions des personnes, et sessions par connexion (§7) |
| `runtime` | délais d'installation, de démarrage et d'arrêt d'un module |
| `limits` | voir §6 |
| `tls` | `default = { certificate, private_key }` (certificat par défaut), `[[tls.certificates]]` (`names`, `certificate`, `private_key`), `reload_interval_seconds` (60, de 5 à 86 400), `handshake_timeout_seconds` (30, de 1 à 300) ; voir §5 |
| `[[listeners]]` | `id` (minuscules, chiffres, `_`, 32 caractères au plus, unique), `protocol` (`smtp`, `submission`, `imap`, `pop3`, `managesieve`), `bind` (une ou plusieurs adresses), `tls` (`none`, `starttls`, `implicit`), `tls_min_version` (`"1.2"` par défaut ou `"1.3"`, écoute chiffrée seulement), `proxy_networks` (réseaux des répartiteurs, §5.3), `max_connections` (facultatif) |
| `observability` | `log_filter`, `json_logs`, `include_target`, `include_thread_ids`, `log_client_ip` (`network` par défaut, ou `full`) |
| `secrets` | section commune aux hôtes (`lyxal_host::services`) : `master_key_id`, `previous_master_key_id` ; les clés elles-mêmes **seulement** par `LYXAL_GROUPWARE__SECRETS__MASTER_KEY` et `LYXAL_GROUPWARE__SECRETS__PREVIOUS_MASTER_KEY` (32 octets en Base64 canonique, lues par `lyxal_crypto::EnvironmentKeyProvider`) : **la même clé que `lyxal-server`** (`LYXAL__SECRETS__MASTER_KEY`), sans quoi les fichiers écrits par l'un ne s'ouvrent pas chez l'autre |
| `storage` | section commune aux hôtes (`lyxal_host::services`) : `disk.root` (support `default`, dossier partagé avec `lyxal-server`), `[storage.s3.<nom>]` (`endpoint`, `region`, `bucket`, `access_key_id`, `secret_access_key` par l'environnement seulement, `path_style`, `allow_http`), `antivirus` (`address` ou `socket`, `timeout_seconds`) : **les mêmes supports nommés que `lyxal-server`** |
| `scheduler` | `workers` (places de chaque exécuteur de file sur ce nœud, 4 par défaut, de 1 à 64) |
| `crypto` | section commune aux hôtes (`lyxal_host::services`) : `application_key_id` ; la clé applicative elle-même **seulement** par `LYXAL_GROUPWARE__CRYPTO__APPLICATION_KEY` (32 octets en Base64 canonique) : **la même clé que `lyxal-server`** (`LYXAL__CRYPTO__APPLICATION_KEY`), qui scelle les clés de signature des jetons de `lyxal_auth` ; **obligatoire** dès qu'une écoute `submission`, `imap` ou `pop3` existe (démarrage refusé sinon : `GROUPWARE_APPLICATION_KEY_MISSING`, décisions E30 et I6) |
| `mail` | `storage_backend` (support des fichiers du courrier, `default` par défaut ; doit exister dans `[storage]` dès qu'un support est déclaré) |
| `imap` | IMAP (§4 quinquies) : `max_line_bytes` (65 536, 8 192 à 1 Mio), `max_command_bytes` (1 Mio, 64 Kio à 16 Mio), `max_append_bytes` (50 Mio, 1 Mio à 1 Gio), `max_auth_failures` (3, 1 à 10), `unauthenticated_timeout_seconds` (60, 10 à 600), `authenticated_timeout_seconds` (1 800, 1 800 à 7 200), `max_connections_per_account` (20, 1 à 1 000, par nœud), `commands_per_minute_per_account` (2 000, 10 à 100 000), `max_selected_messages` (2 000 000), `fetch_batch` (500, 50 à 5 000), `max_binary_bytes` (64 Mio), `max_copy_messages` (100 000), `write_attempts` (5, 1 à 10) ; contrôlés au démarrage, réglage fautif nommé |
| `reports` | `enabled` (`false` ; `true` : rapports émis, §4 octies et §4 nonies : collecte des résultats TLS de l'envoi et DMARC de la réception, tâche `mail.report_send`) ; `organization` (nom de l'organisation qui rapporte, 1 à 256 caractères), `contact` (adresse de contact des rapports), `from` (adresse d'expéditeur des rapports, expéditeur des modules d'un domaine actif) : **exigés** quand `enabled` (sous-lot 7c) ; rapports DMARC et TLS reçus (§4 bis, sous-lot 7a) : `max_part_bytes` (10 Mio, 64 Kio à 64 Mio), `max_decompressed_bytes` (50 Mio, de `max(max_part_bytes, 1 Mio)` à 256 Mio), `max_ratio` (200, 10 à 1 000), `max_dmarc_records` (100 000, 1 à 100 000), `max_tls_policies` (1 000, 1 à 100 000), `max_failure_details` (1 000, 1 à 1 000), `max_xml_depth` (32, 8 à 128), `max_text_bytes` (1 024, 256 à 4 096), `max_candidate_parts` (4, 1 à 16), `read_seconds` (10, 1 à 60) ; contrôlés au démarrage, réglage fautif nommé |
| `pop3` | POP3 (§4 sexies) : `max_messages` (100 000, 1 000 à 1 000 000), `mark_seen` (`true`), `max_connections_per_account` (10, 1 à 1 000, par nœud) ; contrôlés au démarrage, réglage fautif nommé |
| `smtp` | réception SMTP (§4 bis) : `hostname` (**obligatoire** dès qu'une écoute `smtp` existe : bannière, `Received`, `EHLO` ; nom de domaine en forme ASCII, celui du MX et du DNS inverse de l'adresse publique du nœud), `authserv_id` (**obligatoire** avec `hostname` : `authserv-id` des `Authentication-Results` écrits à la réception et à la route locale, recopiés au scellement ARC ; nom de domaine en forme ASCII de l'installation, **le même sur tous les nœuds**, par exemple `exemple.fr` ; toute copie reçue qui le porte est retirée), `max_message_bytes` (52 428 800, de 1 Mio à 1 Gio, annoncé par `SIZE`), `max_recipients` (100, 1 à 1 000), `max_messages_per_session` (50, 1 à 1 000), `max_errors` (10, 1 à 100), `max_line_bytes` (4 096, 512 à 65 536), `command_timeout_seconds` (300, 30 à 3 600), `data_timeout_seconds` (180, 30 à 3 600), `session_max_seconds` (1 800, 60 à 86 400), `data_min_bytes_per_second` (1 024, 0 à 1 Mio), `messages_per_network_per_minute` (`[60, 180, 540]`, 1 à 1 000 000), `dmarc_enforce` (`true` ; `false` : résultat DMARC seulement, pour une mise en service progressive) |
| `outbound` | envoi (§4 quater, lot 6) : `enabled` (`false`), `source_ipv4`, `source_ipv6`, `ip_families` (`["ipv4", "ipv6"]`), `smtp_port` (25 ; autre valeur : essais), `allow_private_networks` (`false` ; `true` : essais et développement), `tls` (`opportunistic` ; `disabled` : essais), `max_connections` (100, 1 à 10 000), `connections_per_destination` (4, 1 à 100), `messages_per_connection` (100, 1 à 10 000), `recipients_per_transaction` (100, 1 à 1 000), `claim_batch` (50, 1 à 500), `lease_seconds` (600, 60 à 1 800), `drain_seconds` (30, 1 à 300), délais du dialogue `connect_timeout_seconds` (30), `greeting_timeout_seconds` (300), `ehlo_timeout_seconds` (300), `starttls_timeout_seconds` (60), `mail_timeout_seconds` (300), `rcpt_timeout_seconds` (300), `data_timeout_seconds` (120), `data_block_timeout_seconds` (180), `data_end_timeout_seconds` (600), `idle_timeout_seconds` (60), `mta_sts` (`true` : politiques MTA-STS des destinataires appliquées, §4 octies), `dane` (absent : suit `dns.dnssec` ; `true` exige `dns.dnssec = "trust_ad"` ; DANE à l'envoi, §4 decies), `sts_fetch_timeout_seconds` (30, 1 à 120) ; `[[outbound.destinations]]` (`domain`, `connections`, `messages_per_minute`) ; `[outbound.relay]` (`host`, `port`, `tls` = `starttls` ou `implicit`, jamais en clair, vérifié par `webpki-roots` ; `credentials_path` : chemin `lyxal_secrets` de l'installation, `{ "username": …, "password": … }`). `smtp.hostname` est obligatoire avec `enabled = true` |
| `mta_sts` | écoute HTTPS de la politique MTA-STS de nos domaines (§4 octies, sous-lot 7b) : `enabled` (`false`), `bind`, `host`, `proxy_networks` |
| `dav` | agendas et contacts en HTTPS (§4 duodecies, sous-lot 15b de `lyxal_dav`) : `enabled` (`false`), `bind` (peut être l'adresse de `[mta_sts]`, avec les mêmes `proxy_networks`), `redirect_bind` (HTTP clair, facultatif), `host` (**obligatoire** ; sans `mta-sts.` en tête), `proxy_networks`, `requests_per_minute_per_account` (600, 10 à 100 000), `concurrent_requests_per_account` (8, 1 à 256) |
| `jmap` | courrier, contacts et agendas en JMAP (§4 terdecies) : `enabled` (`false`), `contacts` (`false` : contacts, en lecture et en écriture), `calendars` (`false` : agendas, en lecture), `bind` (peut être l'adresse de `[dav]` ou de `[mta_sts]`, avec les mêmes `proxy_networks`), `host` (**obligatoire** ; peut être celui de `[dav]` ; sans `mta-sts.` en tête), `proxy_networks`, `requests_per_minute_per_account` (600, 10 à 100 000), `concurrent_requests_per_account` (4, 1 à 256), `max_response_bytes` (32 Mio, 16 à 256 Mio) |
| `dns` | résolveur du nœud (`hickory-resolver`, sans validation DNSSEC propre) : `servers` (`ip` ou `ip:port` ; vide : ceux du système, `/etc/resolv.conf`), `timeout_seconds` (5, 1 à 30), `attempts` (2, 1 à 5), `cache_size` (16 384, 0 à 1 000 000), `dnssec` (`off` ; `trust_ad` : bit `AD` d'un résolveur qui valide cru, serveurs explicites tous en boucle locale ou nommés dans `trusted_ad_servers`, 8 au plus ; §4 decies) ; un résolveur récursif local qui valide (Unbound) est recommandé |

Listes dans l'environnement (valeurs séparées par `,`) : `LIMITS__CONNECTIONS_PER_NETWORK`,
`LIMITS__CONNECTIONS_PER_MINUTE`, `LIMITS__DENY_NETWORKS`, `LIMITS__ALLOW_NETWORKS`,
`LIMITS__EXEMPT_NETWORKS`. Les écoutes se règlent dans les fichiers.

Validation au démarrage (`GROUPWARE_CONFIGURATION_INVALID`, réglage fautif nommé au journal) :
identifiants d'écoute uniques et bien formés ; aucune adresse liée deux fois (port HTTP compris) ;
au moins une adresse par écoute ; modes TLS par protocole (§5.1) ; au moins un certificat
déclaré dès qu'une écoute est chiffrée ; noms de certificat uniques et non vides ; réseaux
lisibles ; bornes ci-dessous ; `drain_seconds` inférieur à `runtime.module_stop_timeout_seconds` ;
noms de supports S3 (`snake_case`), antivirus (`address` ou `socket`, délai de 1 à 300 s),
`scheduler.workers` (1 à 64), `mail.storage_backend` déclaré, `smtp.hostname` présent avec une
écoute `smtp` ou `submission`, `smtp.authserv_id` présent avec `smtp.hostname`, `crypto.application_key_id` présent avec la clé applicative, bornes de `[smtp]` et de `[dns]`, serveurs DNS lisibles, `dns.publish.spf` donné avec `[outbound.relay]` quand `dns.publish.enabled` est vrai, `dns.publish.dmarc` sans `rua=` ni `ruf=` (sous-lot 7a), bornes de `[reports]`, `organization`, `contact` et `from` de `[reports]` quand il est actif (sous-lot 7c), `[mta_sts]` complet quand il est actif et ses adresses jamais liées deux fois (sous-lot 7b) (les valeurs de `[dns.publish]` sont contrôlées par `lyxal_core` à chaque déclaration : une valeur refusée est rendue par la tâche `mail.dkim_provision`, `MAIL_INVALID_PARAMETERS`) ; une clé maîtresse sans
identifiant, ou une ancienne clé sans clé active, arrête le démarrage. Avec une écoute `smtp`, un
résolveur impossible à construire (configuration DNS du système illisible, aucun serveur)
arrête le démarrage (`GROUPWARE_DNS_UNAVAILABLE`).

`default.toml` : port HTTP local, **aucune écoute de courrier**. `development.toml` : les huit
écoutes sur `127.0.0.1` et des ports non privilégiés (2525, 2587, 2465, 1143, 1993, 1110, 1995,
4190), avec un certificat de développement **à fournir** (commande `openssl` en tête du
fichier), et `smtp.hostname = "localhost"`. `production.toml` : aucune écoute active ; exemples
commentés (`[tls]`, `[smtp]`, `[dns]`, `[crypto]`, ports 25, 587 et 465, 993 derrière un
répartiteur au lot 8, 995 et `[pop3]` au sous-lot 9e, 4190 et `[managesieve]` au sous-lot 10d, `[outbound] mta_sts`, `[reports] enabled` et `[mta_sts]` au
sous-lot 7b, `[reports] organization`, `contact` et `from` au sous-lot 7c). Les écoutes `submission` de `development.toml` demandent la clé
applicative de développement de `lyxal-server` dans l'environnement.

## 4. Écoutes et acceptation

Un worker `lyxal_mail:mail.listener.<id>` par écoute : criticité `Required` (une écoute arrêtée
rend `lyxal_mail` « malade »), redémarrage sur échec (5 essais, recul exponentiel), délai d'arrêt
= drainage + 5 s. Les sockets sont liées au démarrage et gardées à travers les redémarrages du
worker (aucune fenêtre où le port serait libre). Options : `SO_REUSEADDR`, file d'attente de
1 024, `IPV6_V6ONLY` quand la même configuration lie aussi l'IPv4 sur le même port, repli sur
`0.0.0.0` si l'IPv6 manque ; par connexion `TCP_NODELAY` et keepalive (300 s, 30 s, 4 essais).
`SO_REUSEPORT` n'est pas posé : deux processus ne se partagent jamais un port sans le savoir.
Erreurs d'acceptation passagères ignorées ; autres erreurs comptées, journalisées, recul de
5 ms à 1 s. Chaque connexion est une tâche du `JoinSet` du worker (aucun `tokio::spawn` libre).

Pipeline, dans l'ordre :

| Étape | Contrôle | Échec |
| :- | :--- | :--- |
| 1 | Plafond de l'écoute | fermeture immédiate, sans écriture |
| 2 | PROXY : depuis un réseau de `proxy_networks`, en-tête v1 ou v2 exigé (§5.3) | fermeture, refus `proxy_header` compté |
| 3 | `deny_networks`, puis `allow_networks` si non vide, puis liste de blocage de l'installation (`mail_network_block`, relue toutes les 30 s) | refus `blocked` |
| 4 | Sauf `exempt_networks` : connexions nouvelles par minute, puis connexions ouvertes, par réseau | refus `rate_limited` / `too_many_connections` |
| 5 | Budget mémoire : réservation de base de la connexion | refus `memory_budget` |
| 6 | TLS implicite : poignée de main sous délai | fermeture (alerte TLS envoyée par `rustls`) |
| 7 | Remise à la session du protocole : réception SMTP pour `smtp` (§4 bis), refus « service indisponible » pour les protocoles pas encore écrits | — |

Les étapes 3 et 4 s'appliquent à l'adresse du client : celle de l'en-tête PROXY s'il y en a un.

Sur une écoute `none` ou `starttls`, un refus écrit la ligne du protocole en clair (délai de 5 s)
puis ferme ; sur une écoute `implicit`, il ferme **sans** poignée de main (elle coûterait du
calcul pour un client refusé) et sans écrire en clair. Lignes : SMTP `421 4.7.0`
(limites, blocage) ou `421 4.3.2` (service indisponible, mémoire), IMAP `* BYE`, POP3 `-ERR`,
ManageSieve `BYE`. Les lignes ne contiennent ni l'adresse du client ni le détail interne. Places,
compteurs et réservations sont rendus à la fin de la connexion, quelle qu'en soit l'issue.
Écriture bloquée (client qui ne lit plus) : connexion fermée après 60 s. Délais d'inactivité
transmis aux sessions : SMTP 300 s, IMAP 1 800 s, POP3 600 s, ManageSieve 300 s.

## 4 bis. Réception SMTP (lot 5)

Les écoutes `protocol = "smtp"` sont servies par `lyxal_mail::smtp::SmtpInboundHandler`
(comportement complet : README de `lyxal_mail`, « `lyxal_mail::smtp` »). L'hôte lui remet :

* la session système (`MailStore` du pool) : résolution des destinataires, bannissements ;
* un résolveur DNS par nœud (`HickoryResolver`, section `[dns]`), partagé par toutes les sessions ;
* la chaîne de remise (`DeliveryPipeline`) : antivirus de `[storage.antivirus]` en première étape
  (une analyse par message ; le stockage du courrier n'analyse plus chaque copie, décision S9),
  puis dépôt chiffré par le service du courrier ;
* le budget mémoire des connexions (classe « réception SMTP » pour les messages) ;
* la liste de blocage du nœud, relue toutes les 30 s par le worker `lyxal_mail:mail.block_refresh`
  (criticité `Optional`) et appliquée à l'étape 3 de l'acceptation de toutes les écoutes.

Les clés « fichiers » ouvertes sont gardées 60 s en mémoire (`FileKeys::with_cache`, lectures).
Depuis le lot 6 (sous-lot 6f), la même réception accepte les adresses de retour `rp=<jeton>` des
envois (avis reçus inscrits, remis à l'expéditeur d'un dépôt authentifié), refuse les avis forgés
vers une adresse ordinaire (`backscatter_protection` du domaine) et met en file le transfert des
alias à cibles extérieures (`forward_to`) avant de répondre `250` ; ces transferts et leurs avis
sont envoyés par le worker d'envoi d'un nœud où `[outbound] enabled = true` (§4 quater).

La sonde de `lyxal_mail` passe à « dégradé » si l'antivirus configuré ne répond pas, si le DNS est
en panne sur le nom témoin `smtp.hostname` (une requête par minute au plus), si aucun nœud
`lyxal_server` n'est vivant depuis 10 minutes, ou si un transfert d'alias n'a pas été fait dans
l'heure faute de place dans la limite `forward_messages_per_day` de son organisation.
`/metrics` ajoute, sous `mail.smtp`, les mesures de la réception (messages acceptés et refusés
par motif, rétrodiffusion comprise, destinataires, résultats SPF / DKIM / DMARC, remises
dupliquées évitées, durée des remises, ordre des inscriptions, DNS, bannissements, avis reçus,
transferts, filtres Sieve `sieve_*`, rapports reçus `report_*`), sans aucune adresse.

**Rapports DMARC et TLS reçus** (sous-lot 7a ; comportement : README de `lyxal_mail`, « État
actuel : rapports reçus »). Les messages adressés aux adresses de rapport d'un domaine
(`dmarc-reports@` et `tls-reports@` par défaut) sont lus par la chaîne de remise
(`DeliveryPipeline::with_reports`, bornes de `[reports]`) et rangés en données, jamais déposés
en boîte ; un rapport illisible, hors bornes, étranger au domaine ou en double reçoit `250`
quand même (compté), seule une panne de la base répond `451 4.3.0`. La route locale du worker
d'envoi les traite de la même façon. La maintenance `mail.maintenance` purge les rapports échus
(`report_retention_days` de l'installation, 180 jours) ; son résultat porte `reports` et
`report_rows`.

**Filtres Sieve à la réception** (lot 10, sous-lot 10c ; comportement : README de `lyxal_mail`,
« État actuel : filtres Sieve à la réception »). Quand `[sieve] enabled = true` (par défaut) et
que `smtp.hostname` est posé, l'hôte construit un `lyxal_mail::SieveEngine` sur la session
système (arène de chaque exécution réservée sur le budget mémoire du nœud) et le remet à la chaîne
de remise : il sert le port 25 et la route locale du worker d'envoi. Un refus par le filtre de
tous les destinataires répond `550 5.7.1` (`messages_refused.sieve`). Réglages de `[sieve]`
(bornes contrôlées au démarrage, réglage fautif nommé) : `max_instructions` (10 000, 1 000 à
1 000 000), `max_memory_bytes` (2 Mio, 256 Kio à 32 Mio), `deadline_ms` (200, 10 à 5 000),
`max_body_bytes` (1 Mio, 64 Kio à 16 Mio), `max_variable_bytes` (4 096, 256 à 65 536),
`max_out_messages` (3, 0 à 10), `cache_scripts` (10 000, 0 à 1 000 000). Ces réglages protègent
le nœud ; ce qu'un script peut faire (redirection vers l'extérieur, nombre de redirections,
période des réponses d'absence) se règle par organisation dans `mail_settings`.

**Anti-spam de la remise** (lot 11, sous-lot 11c ; comportement : README de `lyxal_mail`, « État
actuel : anti-spam, étape de la remise »). Quand `[spam] enabled = true` (par défaut) et que le
nœud a le DNS (écoute `smtp` ou `outbound.enabled`), l'hôte construit un `lyxal_mail::SpamEngine`
(session système, résolveur du nœud, coffre-fort pour la clé des listes DNS, budget mémoire du
nœud) et le remet à la chaîne de remise : il sert le port 25 et la route locale du worker
d'envoi. Un message indésirable est rangé en « Junk » ; au-delà du seuil de refus de toutes les
organisations destinataires, la transaction répond `550 5.7.1` (`messages_refused.spam`) ; un
alias ne transfère pas un message indésirable (`forwards_junk`). Aucune liste DNS n'est
interrogée tant que l'exploitant n'en active pas (`spam_dnsbl` de l'installation). Réglages de
`[spam]` (bornes contrôlées au démarrage, réglage fautif nommé) : `max_message_text_bytes`
(1 Mio), `max_body_text_bytes` (256 Kio), `max_attachment_text_bytes` (64 Kio), tous de 64 Kio
à 16 Mio ; `analysis_deadline_ms` (200, 20 à 2 000) ; `dns_deadline_ms` (1 500, 200 à 5 000) ;
`dns_in_flight` (16, 1 à 64) ; `dnsbl_domains` (10, 0 à 50) ; `dnsbl_urls` (20, 0 à 50). Les
seuils et les scores se règlent par organisation dans `mail_settings`. `/metrics` ajoute
`mail.spam` (messages analysés ou non par motif, verdicts, paliers du score, durées, questions
DNS par liste et par issue, étiquettes par nom de règle, refus, transferts sautés), sans
adresse, domaine, adresse IP ni sujet ; la sonde du courrier passe à « dégradé » quand plus de
la moitié des questions aux listes DNS échouent sur 5 minutes.

**Classifieur et apprentissage** (sous-lot 11d ; comportement : README de `lyxal_mail`, « État
actuel : anti-spam, classifieur et apprentissage »). Avec la clé maîtresse du coffre-fort, l'hôte
remet au moteur le dépôt du courrier et les clés « fichiers », inscrit le worker
`lyxal_mail:mail.spam_train` (`Optional`, un par nœud) et sert la tâche `mail.spam_retrain`
(permission `mail.spam_retrain.run`, planification `mail-spam-retrain` toutes les 12 heures ; sur
un nœud sans classifieur : `skipped = classifier_inactive`). Sans clé maîtresse : règles seules.
Réglages : `model_cache_bytes` (256 Mio, 0 à 8 Gio ; 0 : aucun modèle gardé, règles seules),
`train_batch` (200, 1 à 2 000), `train_interval_seconds` (60, 10 à 3 600). `mail.spam` porte
aussi les consultations du classifieur, le cache et l'apprentissage ; la sonde passe à
« dégradé » quand un échantillon attend depuis plus d'une heure ou après trois réentraînements
de suite en échec.

**Réputation, listes d'expéditeurs et adresses pièges** (sous-lot 11e ; README de `lyxal_mail`,
« État actuel : anti-spam, réputation et listes d'expéditeurs »). Aucun réglage de l'hôte : actives
avec le classifieur (clé maîtresse présente), à la réception comme dans le worker d'envoi, qui
compte les adresses à qui un compte a écrit. Sans clé maîtresse, seules les listes d'expéditeurs
s'appliquent. La tâche `mail.spam_retrain` supprime aussi les fichiers de modèle qu'un arrêt brutal
a laissés sans les valider.

**Quarantaine** (sous-lot 11f ; README de `lyxal_mail`, « État actuel : anti-spam, quarantaine »).
Aucun réglage de l'hôte : elle dépend du seul `spam_quarantine_score` de `mail_settings`, absent
par défaut. Aucune route ne la montre avant le lot 13 : ne pas l'activer d'ici là. La tâche de
maintenance retire les messages retenus échus.

## 4 ter. Dépôt authentifié (lot 6, sous-lot 6e)

Les écoutes `protocol = "submission"` (587 en `starttls`, 465 en `implicit` ; `none` refusé, §5.1)
sont servies par `lyxal_mail::submission::SubmissionHandler` (comportement complet : README de
`lyxal_mail`, « `lyxal_mail::submission` »), avec les réglages de `[smtp]` (`hostname`, taille,
destinataires, délais, limites de session). L'hôte lui remet :

* la vérification des mots de passe d'application (décision E30) : `AppPasswordService` de
  `lyxal_auth`, construit sur la session système et la **clé applicative** de `lyxal-server`
  (`[crypto]`, environnement seulement ; sans elle et avec une écoute `submission` ou `imap`,
  démarrage refusé : `GROUPWARE_APPLICATION_KEY_MISSING`), un seul pour le dépôt et IMAP
  (`src/login.rs`, contrat `lyxal_mail::login`) ; adresse IP réelle du client (après PROXY),
  protocole `smtp` (contrôlé par `lyxal_auth` contre ceux choisis à la création du mot de
  passe), connexion chiffrée ; permission `mail.send` exigée. Un protocole non permis
  (`AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`) et un mot de passe qui n'a plus aucun droit
  (`AUTH_APP_PASSWORD_NO_PERMISSION`) sont traduits en `LoginRefusal::Forbidden`, comme une
  permission absente : même réponse qu'un mauvais mot de passe pour le client, mesure
  `forbidden` à part, pour tous les protocoles ;
* pour chaque connexion réussie, un client SurrealDB **au nom de l'utilisateur** : session d'une
  connexion sans compte (`lyxal_host::persons`), rendue une fois le jeton d'accès accepté (accès
  `lyxal_auth_<emplacement>` défini par `lyxal-server`) ; `AppPasswordService::renew` en ouvre
  une neuve une minute avant l'expiration ; le pool reste à la session système ;
* la session système (destinataires des domaines de l'installation, fichier et clôture du
  dépôt), le service du courrier (écriture chiffrée), l'antivirus de `[storage.antivirus]`, le
  budget mémoire et la liste de blocage du nœud (aucun bannissement écrit par le dépôt).

`/metrics` ajoute, sous `mail.submission`, les mesures du dépôt (sessions, messages mis en file
et refusés par motif, authentifications par issue, usurpations refusées), sans adresse ni compte.
Le message déposé est ensuite envoyé par le worker d'envoi (§ 4 quater).


## 4 quinquies. IMAP (lot 8, sous-lots 8c et 8d)

Les écoutes `protocol = "imap"` (143 en `starttls`, 993 en `implicit` ; `none` refusé, §5.1) sont
servies par `lyxal_mail::imap::ImapHandler` (comportement complet : README de `lyxal_mail`,
« `lyxal_mail::login` et `lyxal_mail::imap` »), avec les réglages de `[imap]`. L'hôte lui remet
l'authentificateur commun (mots de passe d'application, permission `mail.mailbox.access`,
protocole `imap` permis au mot de passe par `lyxal_auth`, nom du logiciel donné par `ID`, client SurrealDB
au nom de l'utilisateur), la lecture et le dépôt des messages (stockage chiffré de l'hôte) et le
budget mémoire du nœud. `/metrics` ajoute, sous `mail.imap`, les mesures d'IMAP (sessions par état,
authentifications par issue, commandes par nom et par issue, octets, messages lus, déposés,
copiés, déplacés, effacés, conflits, veilles, relectures, et celles du hub des notifications
`changes.*` ; aucune adresse, aucun compte, aucun dossier).

Veille et notifications (sous-lot 8d) : avec une écoute `imap`, l'hôte inscrit le worker
`lyxal_mail:mail.changes` (`ChangesWorker`, criticité `Optional`, commun avec JMAP), qui tient deux
requêtes `LIVE SELECT` sur la connexion fixe de la session système et réveille en mémoire les seules
sessions du compte changé (hub `ChangeHub` remis au handler) ; aucune donnée de la boîte ne passe
par elles. Sans requête active, les sessions en veille relisent
leur dossier toutes les 30 s et la sonde de `lyxal_mail` passe à « dégradé » au-delà d'une
minute. Réglages de `[imap]` : `idle_timeout_seconds` (1 800, 300 à 7 200),
`idle_keepalive_seconds` (120, 0 à 600 ; un répartiteur garde les connexions inactives plus
longtemps que ce délai), `notify_coalesce_ms` (100, 10 à 5 000). Sur plusieurs nœuds, chacun
tient sa requête : une remise sur l'un réveille les veilles de l'autre.

Index plein texte (lot 9, sous-lots 9b et 9c ; README de `lyxal_mail`, « État actuel : index plein
texte ») : avec la clé maîtresse du coffre-fort et `search.enabled` (vrai par défaut), l'hôte
construit l'index du nœud (`lyxal_mail::SearchIndex` : session système, stockage, clés
« fichiers » avec leur cache), l'inscrit dans le dépôt et la remise (jetons écrits après
l'inscription, hors de sa transaction), le remet à IMAP (recherche par l'index) et inscrit le
worker `lyxal_mail:mail.search_index` (`SearchIndexWorker`, criticité `Optional`, un par nœud ;
au repos, il remet à indexer les contenus rangés par une version plus basse du découpage, par
exemple après la mise à jour qui ajoute le texte des pièces jointes).
Sans clé maîtresse ou avec `search.enabled = false`, IMAP cherche le texte par la lecture bornée
du lot 8. Réglages de `[search]` : `languages` (`["fr", "en"]`, 1 à 4 codes ISO 639-1 d'une
langue à racines ; la première sert aux messages dont la langue n'est pas détectée), `batch`
(32, 1 à 32 contenus par lot du worker), `lease_seconds` (300, 30 à 3 600), `idle_seconds` (5,
1 à 600), `timeout_seconds` (5, 1 à 60 : découpage d'un message), `max_text_bytes` (1 Mio,
64 Kio à 16 Mio, pièces jointes comprises) ; texte des pièces jointes (sous-lot 9c, PDF non
chiffrés, Office Open XML, OpenDocument, EPUB, RTF) : `attachment_max_count` (64, 0 à 1 000
pièces lues par message ; 0 : noms seulement), `attachment_max_bytes` (64 Mio, 1 à 256 Mio par
document), `attachment_max_part_bytes` (64 Mio, 1 Mio à 1 Gio décompressés par partie d'archive
ou flux PDF), `attachment_max_decompressed_bytes` (256 Mio, 1 Mio à 1 Gio pour tout le message),
`attachment_seconds` (3, au moins 1 et moins que `timeout_seconds` : un document trop lent est
coupé, le corps reste indexé).

Tri et fils (lot 9, sous-lots 9d et 9f ; README de `lyxal_mail`, « Tri et fils ») : IMAP
annonce `SORT`, `SORT=DISPLAY`, `ESORT`, `THREAD=ORDEREDSUBJECT` et `THREAD=REFERENCES` ; la
recherche est celle de `SEARCH` (par l'index quand l'hôte le fournit), le tri et les fils sont
calculés dans le nœud, en mémoire réservée sur son budget. Réglages de `[imap]` :
`sort_max_messages` (200 000, 100 à 2 000 000 messages trouvés par `SORT`) et
`thread_max_messages` (100 000, 100 à 1 000 000 par `THREAD`) ; au-delà, `NO [LIMIT]` sans rien
lire. Aucun worker ni aucune section nouvelle.

## 4 sexies. POP3 (lot 9, sous-lot 9e)

Les écoutes `protocol = "pop3"` (110 en `starttls`, 995 en `implicit` ; `none` refusé, §5.1 ;
ALPN `pop3` ; délai d'inactivité 600 s) sont servies par `lyxal_mail::pop3::Pop3Handler`
(comportement complet : README de `lyxal_mail`, « État actuel : `lyxal_mail::pop3` »), avec
les réglages de `[pop3]`. L'hôte lui remet l'authentificateur commun (mots de passe
d'application, permission `mail.mailbox.access`, protocole `pop3` permis au mot de passe par `lyxal_auth`,
client SurrealDB au nom de l'utilisateur) et la lecture des messages (stockage chiffré de
l'hôte) ; la mémoire vient de la réservation de chaque connexion sur le budget du nœud. Boîte =
`INBOX` seule, `APOP` non offert, effacements à `QUIT`, aucun verrou de la boîte (IMAP et POP3
cohabitent). Réglages de `[pop3]` : `max_messages` (100 000, 1 000 à 1 000 000 ; au-delà, les
plus anciens seuls), `mark_seen` (`true` : `RETR` pose `\Seen`), `max_connections_per_account`
(10, 1 à 1 000, par nœud) ; contrôlés au démarrage, réglage fautif nommé. Aucun worker ni aucune
table nouvelle. `/metrics` ajoute, sous `mail.pop3`, les mesures de POP3 (sessions,
authentifications par issue, commandes par nom et par issue, octets, messages lus et effacés,
boîtes coupées, conflits ; aucune adresse, aucun compte). Essais avec des clients indépendants
(sous-lot 9f, hors CI) : `scripts/conformance/pop3.sh` lance l'essai `pop3test_server`
(`tests/it/pop3test.rs` : hôte complet, écoutes `pop3` et `pop3s`, six messages remis) puis
`poplib` de Python et `fetchmail` (README de `lyxal_mail`, « Conformité : clients POP3 »).

## 4 septies. ManageSieve (lot 10)

Les écoutes `protocol = "managesieve"` (4190 en `starttls` ; `none` refusé, §5.1 ; ALPN
`managesieve` ; délai d'inactivité 300 s) sont servies par
`lyxal_mail::managesieve::ManageSieveHandler` (comportement complet : README de `lyxal_mail`,
« État actuel : `lyxal_mail::managesieve` »), avec les réglages de `[managesieve]`. L'hôte lui
remet l'authentificateur commun (mots de passe d'application, permission `mail.mailbox.access`,
protocole `managesieve` permis au mot de passe par `lyxal_auth`, client SurrealDB au nom de l'utilisateur) ;
les scripts sont rangés, compilés et activés par les fonctions `fn::mail_sieve_*` au nom de
l'utilisateur, la mémoire des littéraux vient de la réservation de chaque connexion sur le budget
du nœud. Une écoute `managesieve` exige la clé applicative (`GROUPWARE_APPLICATION_KEY_MISSING`).
Réglages de `[managesieve]` : `max_connections_per_account` (5, 1 à 1 000, par nœud),
`commands_per_minute_per_account` (120, 10 à 100 000 ; au-delà, commandes retardées) ;
contrôlés au démarrage, réglage fautif nommé. Aucun worker ni aucune table nouvelle. `/metrics`
ajoute, sous `mail.managesieve`, les mesures de ManageSieve (sessions, authentifications par
issue, commandes par nom et par issue, octets, scripts rangés, vérifiés, refusés, activés et
supprimés, littéraux refusés ; aucune adresse, aucun compte, aucun nom de script).

Conformité (sous-lot 10e, hors CI) : `scripts/conformance/managesieve.sh` lance l'essai ignoré
`managesievetest_server` (hôte complet sur une base embarquée neuve, écoute `managesieve` en
`STARTTLS` sur le certificat d'essai de `mail.example.test`, mot de passe d'application de jean,
ligne `MANAGESIEVETEST host= port= user= pass= ca= name=` écrite au démarrage, durée
`LYXAL_MANAGESIEVETEST_SECONDS`, 600 s par défaut), puis fait dialoguer `sievelib` 1.6.0 et
`sieve-connect` 0.90 : passage du 4 décembre 2026 sans écart (README de `lyxal_mail`,
« Conformité : clients ManageSieve »).

## 4 quater. Envoi (lot 6, sous-lot 6d)

Avec `[outbound] enabled = true`, l'hôte inscrit le worker `lyxal_mail:mail.outbound`
(`OutboundDispatcher`, README de `lyxal_mail`, « État actuel : worker d'envoi ») et lui remet :
la session système, le stockage (contenus chiffrés lus en flux), le résolveur du nœud (construit
dès qu'une écoute `smtp` existe ou que l'envoi est actif), la chaîne de remise du lot 5 (route
locale, avis), le coffre-fort (consommateur `lyxal_mail` : clés DKIM, identifiants du relais ;
absent sans clé maîtresse) et le **TLS côté client de l'hôte** (`HostTlsConnector` :
`tokio_rustls::TlsConnector` sur `lyxal_crypto::tls_client_config`, mode `Opportunistic` vers
les MX, `WebPki` vers le relais ; règle 10 du §11.3 : seul l'hôte tient `tokio-rustls`).

La tâche `mail.dkim_provision` (`seeds/groupware_tasks.surql`, toutes les 10 minutes, handler de
l'hôte) crée les clés DKIM des domaines actifs ; avec `[dns.publish]` (actif par défaut), elle
déclare à `lyxal_infra` le MX, le SPF, le DMARC et les clés DKIM de chaque domaine actif, relit
leur état et retire ceux des domaines désactivés ou supprimés (README de `lyxal_mail`, « État
actuel : publication DNS ») ; elle active une clé quand `lyxal_infra` la dit publiée, sinon quand
le résolveur du nœud la montre ; sans clé maîtresse, elle ne fait rien (`skipped`). Résultat :
`created`, `activated`, `activated_by_infra`, `pending`, `declared`, `released`, `failed`.

`[dns.publish]` (README de `lyxal_infra`, §3.1 ; décision I14) : `enabled` (vrai), `mx_hosts`
(défaut : `smtp.hostname`, priorité 10 ; 5 au plus), `spf` (défaut :
`v=spf1 a:<smtp.hostname> [ip4:<outbound.source_ipv4>] [ip6:<outbound.source_ipv6>] -all` ;
**obligatoire** avec `[outbound.relay]` : jamais déduit de `outbound.relay.host`, dont le nom de
connexion n'a souvent aucune politique SPF, `include:` d'un tel nom donnant `permerror` chez
chaque destinataire ; y mettre le nom SPF publié par le fournisseur du relais),
`dmarc` (`v=DMARC1; p=none` ; **sans** `rua=` ni `ruf=`, refusés au démarrage :
`rua=mailto:<dmarc_report_local>@<domaine>` est ajouté pour chaque domaine, avec le TXT
`_smtp._tls` des rapports TLS, sous-lot 7a),
`ttl` (3 600 s). Sans `smtp.hostname` et sans les valeurs qu'il remplace, rien n'est déclaré. Les
mêmes valeurs sur tous les nœuds (celui qui réserve la tâche déclare les siennes) ; réglages
par domaine au lot 13 du courrier. Les enregistrements ne sont écrits chez l'hébergeur que si
`lyxal-server` pilote une zone rattachée qui couvre le domaine et nomme son organisation dans
`tenants` ; sinon le domaine reste `unmanaged` et ses enregistrements se publient à la main. La maintenance `mail.maintenance` purge aussi la file
d'envoi (`fn::mail_queue_purge`). `/metrics` ajoute `mail.outbound` (destinataires remis,
relayés, retentés et en échec par étape, connexions ouvertes et réutilisées, TLS utilisé, non
offert, en repli, durée des transactions, destinations injoignables, envois signés et non signés,
avis produits et supprimés), sans adresse ni domaine ; la sonde de `lyxal_mail` passe à
« dégradé » quand la file a 15 minutes de retard, qu'une clé DKIM attend sa publication depuis
24 heures, ou qu'un contenu a été illisible dans l'heure. Journal : destination désignée par une
empreinte courte, sauf `observability.log_recipient_domain = "full"` (niveau `debug`).

Exigences d'exploitation : port 25 sortant ouvert (sinon `[outbound.relay]`), DNS inverse de
l'adresse sortante égal à `smtp.hostname`, SPF, enregistrements DKIM, DMARC et MX publiés (par
`lyxal_infra` dans une zone rattachée, sinon à la main : `fn::mail_dkim_key_list`). Limites par nœud : sur plusieurs nœuds, elles s'additionnent.

## 4 octies. MTA-STS et collecte TLS (sous-lot 7b)

Comportement : README de `lyxal_mail`, « État actuel : MTA-STS et collecte TLS ».

**Politiques des destinataires.** Avec `[outbound] mta_sts = true` (défaut) et l'envoi actif sans
relais, l'hôte remet au worker d'envoi un lecteur de politiques (`OutboundPolicyFetcher` de
`lyxal_mail`, par `lyxal_outbound`, délai `sts_fetch_timeout_seconds`) ; sous `enforce`, le TLS
de l'hôte (`HostTlsConnector`) est demandé en mode vérifié (`WebPki`) avec le nom du MX. Un
certificat refusé est classé par l'hôte (lecture de l'erreur de `rustls`) : dates →
`certificate-expired`, nom → `certificate-host-mismatch`, autorité, signature, encodage,
révocation ou usage → `certificate-not-trusted`, le reste → `validation-failure`. La tâche
`mail.sts_refresh` (`seeds/groupware_tasks.surql`, toutes les heures, permission
`mail.sts_refresh.run`, handler inscrit sur chaque nœud) relit les politiques qui expirent ; sur
un nœud sans MTA-STS, elle rend `skipped: mta_sts_inactive`.

**Collecte TLS.** Avec `[reports] enabled = true` sur un nœud qui envoie ou reçoit au port 25
(résolveur DNS construit), l'hôte crée le registre du nœud (`ReportLedger`), le remet au worker
d'envoi et à la réception SMTP (§4 nonies) et inscrit le worker `lyxal_mail:mail.report_ledger`
(écriture chaque minute et à l'arrêt). La réception des rapports (§4 bis) n'en dépend pas.

**Politique de nos domaines.** Section `[mta_sts]` : `enabled` (`false`), `bind` (adresses de
l'écoute HTTPS, par exemple `[::]:443`), `host` (nom public de l'écoute, cible des `CNAME
mta-sts.<domaine>`), `proxy_networks` (réseaux des répartiteurs, en-tête PROXY exigé depuis
eux). Avec `enabled = true`, démarrage refusé sans adresse, sans `host` (nom DNS complet), sans
certificat dans `[tls]` ou sans MX (`dns.publish.mx_hosts`, sinon `smtp.hostname`). Les sockets
sont liées avec les autres ports, avant toute installation (`net::https::HttpsSockets`), puis servies
par le worker HTTPS du nœud (`lyxal_mail:mail.https`, `Required`), partagé avec `[dav]` et `[jmap]` : TLS des
certificats de `[tls]` (SNI ; HTTP/2 seulement quand `[dav]` ou `[jmap]` est actif), HTTP par
`lyxal_host::http::serve_connection`, listes et limites communes du §6, arrêt gracieux (`hyper-util`,
`server-graceful`) dans `limits.drain_seconds`.
Seul `GET` (ou `HEAD`) `/.well-known/mta-sts.txt` répond, quand le nom de `Host` (sans port,
point final ni casse ; autorité en HTTP/2) est celui de la poignée de main et commence par
`mta-sts.` : `200` `text/plain` avec la politique du domaine (`fn::mail_sts_policy_serve`, MX de
la configuration) ; tout autre cas : `404`. Réponses gardées 60 s par nœud ; base en panne :
`503`, non gardé. Avec `[dns.publish]`, la tâche `mail.dkim_provision` déclare TXT `_mta-sts` et
`CNAME mta-sts` des domaines en `testing` ou `enforce` dont `mta-sts.<domaine>` est couvert par un
nom de `[[tls.certificates]]` (nom exact ou `*.<domaine>`) ; un domaine non couvert met la sonde
en « dégradé ».

## 4 nonies. Rapports émis (sous-lot 7c)

Comportement : README de `lyxal_mail`, « État actuel : rapports émis ».

**Collecte DMARC.** Le registre du nœud (§4 octies) est aussi remis à la réception SMTP : chaque
message reçu au port 25 dont le domaine `From:` publie une politique DMARC avec `rua=` y est
compté à la décision DMARC.

**Envoi.** Section `[reports]` : `organization`, `contact` et `from` exigés quand `enabled`
(démarrage refusé sinon, réglage nommé). `from` doit être, dans la base, un expéditeur des modules
(`module_senders`) d'un domaine actif ; sinon chaque dépôt est refusé
(`MAIL_REPORT_SENDER_INVALID`) et le travail repris. La tâche `mail.report_send`
(`seeds/groupware_tasks.surql`, toutes les heures, chevauchement `skip`, permission
`mail.report_send.run`, handler inscrit sur chaque nœud) écrit les rapports des jours clos et
les remet : `mailto:` par la file d'envoi de `lyxal_mail` (origine `report`), `https:` (TLS-RPT)
par `lyxal_outbound` (`OutboundReportPoster`, destination choisie avec contrôle SSRF complet).
Elle rend `{ jobs, sent, skipped, failed, messages, posts, truncated }` ; sur un nœud sans
`[reports] enabled` ou sans DNS, `skipped: reports_disabled`. Les mêmes nombres, cumulés depuis
le démarrage du nœud, avec les passages et les passages arrêtés par une erreur, sont rendus par
`/metrics` (`mail.reports_sent`, §7).

## 4 decies. DANE à l'envoi (sous-lot 7e)

Comportement : README de `lyxal_mail`, « État actuel : DANE à l'envoi ». Avec `[dns] dnssec =
"trust_ad"` sur un nœud qui a un résolveur (écoute `smtp` ou envoi actif), l'hôte inscrit la sonde
DNSSEC (worker `lyxal_mail:mail.dnssec_probe`, `SOA` de la racine au démarrage puis toutes les 10
minutes) et la branche sur la sonde de santé du module (« dégradé » tant que le résolveur ne rend
pas de réponse validée). Le worker d'envoi applique DANE sans relais, avec TLS opportuniste et
`[outbound] dane` non coupé ; le TLS de l'hôte (`HostTlsConnector`) reçoit alors la vérification
`Dane` (configuration construite par connexion par `lyxal_crypto`, aucune reprise de session) et
classe un refus comme sous MTA-STS. Un résolveur local qui valide (Unbound, Knot Resolver) est à
installer par l'exploitant ; aucune validation DNSSEC n'est faite par Lyxal.

## 4 undecies. REQUIRETLS (sous-lot 7f)

Comportement : README de `lyxal_mail`, « État actuel : REQUIRETLS ». Aucun réglage : les écoutes
`smtp` (après `STARTTLS`) et `submission` (après `STARTTLS` au port 587, d'emblée au port 465)
annoncent `REQUIRETLS` et acceptent le paramètre de `MAIL FROM` ; hors TLS, `530 5.7.10`. Le
worker d'envoi n'envoie un message `REQUIRETLS` qu'en TLS vérifié par le TLS de l'hôte
(`HostTlsConnector` : `WebPki` avec le nom du MX, ou `Dane`) vers un MX au nom validé : il faut
donc `[outbound] dane` avec un résolveur qui valide, ou une politique MTA-STS chez le
destinataire ; sans l'un ni l'autre, ces messages restent en file puis reviennent en avis
(`5.7.10`). Avec un relais (`[outbound.relay]`), le relais doit annoncer `REQUIRETLS`.

## 4 duodecies. DAV : agendas et contacts (sous-lots 15b à 15d de `lyxal_dav`)

Section `[dav]`, désactivée par défaut. Services inscrits, chacun annoncé et publié dans le DNS :

| Service | Module | Permission | Capacité | DNS |
| :--- | :--- | :--- | :--- | :--- |
| agendas (`src/calendar.rs`) | `lyxal_calendar` | `calendar.access` | `calendar-access`, `calendar-auto-schedule`, `calendar-availability` | `_caldavs._tcp` |
| contacts (`src/contacts.rs`) | `lyxal_contacts` | `contacts.access` | `addressbook` | `_carddavs._tcp` |

* **Écoute** : worker `lyxal_mail:mail.https`. Une même adresse sert `[dav]`, `[jmap]` et `[mta_sts]`. Le nom
  demandé (`Host`, ou l'autorité en HTTP/2) doit être celui de la poignée de main, à **chaque
  requête** ; sinon `404`.
* **HTTP clair** (`redirect_bind`) : `/.well-known/caldav` et `/.well-known/carddav` renvoient en
  `301` vers `https://<host>/dav/` ; le reste répond `403`, sans demander de mot de passe.
* **Découverte par l'adresse électronique** (RFC 6764) : avec `[dns.publish]`, `lyxal_mail` déclare
  pour chaque domaine de courrier actif, et pour les seuls services inscrits,
  `_caldavs._tcp.<domaine>` et `_carddavs._tcp.<domaine>` : `SRV 0 1 443 <host>` et
  `TXT "path=/dav/"`. Un domaine hors d'une zone rattachée, ou une installation sans courrier, les
  publie à la main. Le port 443 du nom `host` doit donc mener à cette écoute.
* **Connexion** : HTTP Basic, mot de passe d'application au protocole `dav` et au moins une permission
  d'un service inscrit. Mot de passe faux, compte inconnu, autre protocole, droit manquant et adresse
  verrouillée donnent la même réponse `401`, et la connexion est fermée. `lyxal_auth` recontrôle la
  session à chaque requête : une révocation prend effet à la suivante.
* **Sans mot de passe** : `OPTIONS` et `/.well-known` seulement.
* **Adresses** : `/dav/`, `/dav/<organisation>/principals/<identité>/`, et tout ce qui est sous le
  segment d'un service permis (`/dav/<organisation>/calendars/…`), rendu par son magasin. Une adresse
  inconnue, invisible ou d'une autre organisation répond le même `404`. Les adresses fixes ne se
  modifient pas (`403`).
* **Moteur** : celui de `lyxal_dav`, sur un seul magasin (`src/dav/site.rs`) qui réunit les adresses
  fixes et les magasins des services. L'annuaire de l'organisation n'est pas encore servi : une
  recherche de personnes ne trouve rien (lot 17).
* **Limites** : corps de 1 Mio (`413`), reçu en 30 s (`408`) ; mémoire du corps et de son analyse
  réservée avant la lecture (`503`) ; par compte, 600 requêtes par minute et 8 à la fois (`429`) :
  l'envoi d'un gros agenda, un objet par requête, attend donc entre deux séries.
  Une réponse de plus de 64 Kio s'écrit au rythme du client, par morceaux. S'il n'en demande plus la
  suite pendant 60 s (HTTP/2, connexion gardée vivante), elle est abandonnée, sa mémoire et sa place
  rendues, et la connexion se ferme en 30 s au plus : `hyper` ne sait pas couper une réponse seule.
* **Journal** : méthode, modèle de route, statut, code, durée, tailles. Jamais l'adresse demandée, le
  compte ni l'adresse IP. Mêmes comptes dans `/metrics` (`mail.https`).
* **Relevés** (`dav_measures`, client TLS, hôte non optimisé, serveur SurrealDB 3.3.4 sur la même
  machine, 400 requêtes) : `PROPFIND` connecté, médiane 4,9 ms, 95ᵉ centile 6,9 ms (objectif : 10 ms).
  Refus : 22 ms en médiane, compte inconnu ou mauvais mot de passe, sans écart entre les deux.

### Import de fichiers `.ics` et `.vcf` (sous-lot 20b)

Sur le même nom, avec le même mot de passe d'application et les mêmes limites par compte. Réponses JSON au
contrat `{ ok, data, error }`.

| Demande | Réponse |
| :--- | :--- |
| `POST /api/v1/calendars/<agenda>/import`, `Content-Type: text/calendar` ; choix `?duplicates=skip\|replace&elsewhere=skip\|import` | `202 { import }` |
| `POST /api/v1/contacts/<carnet>/import`, `Content-Type: text/vcard` (`text/x-vcard`, `text/directory`) ; choix `?duplicates=skip\|replace&similar=import\|skip` | `202 { import }` |
| `GET /api/v1/imports/<import>` | état, comptes, rang et code des 100 premiers éléments signalés |

`<agenda>` et `<carnet>` : dernier segment de l'adresse DAV de la personne. Le premier choix est celui par
défaut ; leur sens est dans [`lyxal_calendar`](../../crates/lyxal_calendar/README.md#import-dun-fichier-ics)
et [`lyxal_contacts`](../../crates/lyxal_contacts/README.md#import-dun-fichier-vcf).

* **Fichier** : 20 Mio (`413`), reçu en 2 minutes (`408`), en mémoire seulement ; sa taille et 32 Mio de
  travail sont réservés avant la lecture et rendus à la fin de l'import (`503` si le budget manque).
* **Deux imports à la fois par nœud** (`429`, `Retry-After: 30`), un par personne et par module (`409`). Le
  droit d'écrire est contrôlé avant de lire le corps.
* **Worker** `lyxal_calendar:calendar.import`, pour les deux modules. À l'arrêt du nœud, le lot en cours se
  termine et le suivi se dit `interrupted` ; après une panne, il le dit au bout de 2 minutes. Remettre le
  même fichier reprend sans doublon.
* **Mesures** : `imports.done`, `.interrupted`, `.failed`, `.written`, `.refused`, `.micros`,
  `limited.imports` ; journal : issue, octets, comptes et durée. Ni nom, ni adresse, ni identifiant.
* **Relevés** du 30 décembre 2026 (`imports::measures` : hôte non optimisé, serveur SurrealDB 3.3.4 sur la même
  machine, très chargée ; éléments de 0,8 Kio) :

| Fichier | Importé | Remis | Objectif | Mémoire de plus dans l'hôte |
| :--- | -: | -: | -: | -: |
| 1 000 événements | 17,7 s | 2,0 s | 20 s | 6 Mio |
| 10 000 fiches | 174 s | 20 s | 180 s | 12 Mio (15 remis) ; objectif : 100 |

### Adresses `.ics` d'agenda (sous-lot 20a)

| Demande | Réponse |
| :--- | :--- |
| `POST /api/v1/calendars/<agenda>/feeds`, `Authorization: Bearer <jeton de session>`, JSON `{ label, level, expires_at? }` (4 Kio) | `201 { feed, url, label, level, expires_at }` ; l'adresse n'est plus jamais rendue |
| `GET`, `HEAD /feeds/<jeton>.ics` | `200` ou `304` (`ETag`), sans aucune connexion |

* **Seule route qui lit un jeton de `lyxal_auth`** : session interactive d'une personne, dans son organisation. Un
  mot de passe d'application n'y crée rien (`401`). Il faut `crypto.application_key`, la même que `lyxal-server`.
* **Une seule réponse `404`** pour une adresse inconnue, mal formée, révoquée, échue ou dont un droit manque.
* **Rien à moitié** : le fichier est écrit entier avant le premier octet ; une panne rend `503`.
* **Débits par nœud** (`429`) : par adresse, 600 demandes et 30 lectures entières par heure, 2 à la fois ; par
  réseau, 300, 900 et 2 700 échecs par heure (adresse, `/26`, `/21` ; IPv6 `/64`, `/48`, `/32`).
* **L'adresse n'est écrite nulle part**, erreurs `5xx` comprises : le journal ne connaît que `/feeds/{feed}`. Un
  répartiteur placé devant l'hôte journalise souvent le chemin : l'exclure de ses journaux.
* **Événements manquants** (plus de 5 000 objets ou de 10 Mio, ou texte illisible) : avertissement au journal, avec
  leur nombre seulement, et mesures `feeds.cut` et `feeds.unreadable`. Débits atteints : `limited.feeds`.
* **Relevés** du 30 décembre 2026 (`feeds::measures` : client TLS, hôte non optimisé, serveur SurrealDB 3.3.4 sur la
  même machine, très chargée ; 500 objets, 416 Kio) : fichier entier, médiane 384 ms, 95ᵉ centile 681 ms (objectif :
  800 ms) ; `304`, médiane 8 ms, 95ᵉ centile 16 ms (objectif : 10 ms, **non prouvé** ; à
  remesurer en version optimisée au sous-lot 20j).

### Conformité

* **Conformité des agendas** : `scripts/conformance/caldav.sh`, résultats dans
  [`lyxal_calendar`](../../crates/lyxal_calendar/README.md#conformité).
* **Conformité `litmus`** 0.13 (outil extérieur, 27 décembre 2026, magasin d'essai, TLS) : suites
  `basic`, `copymove`, `props` et `http`, 62 essais, aucun échec ; un essai passé (`100-continue`, que
  l'outil ne fait pas en TLS). Deux avertissements : pas de verrou (classe 2 non annoncée, voulu), et
  `DELETE` d'une adresse suivie de `#…` exécuté, car la bibliothèque HTTP retire ce suffixe, qu'aucun
  logiciel n'a le droit d'envoyer. Relancer : essai ignoré `litmus_server` (adresse et accès écrits
  dans `DAV_LITMUS_READY`, `dav.example.test` mené vers `127.0.0.1`), puis `litmus -k`.

Code : `src/net/https.rs`, `src/dav/`, `src/web/` (connexion, corps, réponses longues et mesures,
communs avec JMAP), `src/login.rs` (connexion commune à tous les protocoles).

## 4 terdecies. JMAP : courrier (sous-lots 12c à 12h de `lyxal_mail`), contacts (20g) et agendas (20h)

Section `[jmap]`, désactivée par défaut. Lecture, synchronisation, recherche, écriture, envoi, réponse d'absence et filtres
(ces deux derniers avec `[sieve]`) dans une
boîte ; méthodes : [`lyxal_mail`](../../crates/lyxal_mail/README.md), « JMAP en lecture »,
« recherche JMAP », « JMAP en écriture », « identités et envoi JMAP » et « absence et scripts par JMAP ». La recherche dans le texte demande l'index du nœud (`[search]`).

Avec `contacts = true` : contacts en lecture et en écriture, dans la même session
([`lyxal_contacts`](../../crates/lyxal_contacts/README.md), « JMAP »). Avec `calendars = true` : agendas en lecture
([`lyxal_calendar`](../../crates/lyxal_calendar/README.md), « JMAP »).

| Adresse | Réponse |
| :--- | :--- |
| `GET /.well-known/jmap` | objet session |
| `POST /jmap/api` | réponse aux méthodes |
| `POST /jmap/upload/<compte>/` | contenu téléversé : identifiant, type et taille |
| `GET /jmap/download/<compte>/<contenu>/<nom>?type=<type>` | contenu |
| `GET /jmap/eventsource/?types=&closeafter=&ping=` | flux des changements (EventSource) |
| `GET /jmap/ws/` | WebSocket, sous-protocole `jmap` : requêtes et changements |

* **Écoute** : celle de DAV (§4 duodecies), même contrôle du nom à chaque requête. Le nom peut être
  commun : `/jmap/` et `/.well-known/jmap` vont à JMAP, le reste à DAV.
* **Découverte** (RFC 8620 §2.2) : avec `[dns.publish]`, `lyxal_mail` déclare pour chaque domaine de
  courrier actif `_jmap._tcp.<domaine>` : `SRV 0 1 443 <host>`.
* **Connexion** : HTTP Basic, mot de passe d'application au protocole `jmap` et permission d'un
  service inscrit au moins, soit `mail.mailbox.access` pour le courrier, `contacts.access` pour les contacts servis ou `calendar.access` pour les agendas servis ; l'envoi demande aussi `mail.send`. Mêmes refus, tous identiques, et même contrôle à chaque requête que DAV.
* **Session** : un compte personnel dans l'organisation du mot de passe, commun au courrier, aux
  contacts et aux agendas, sous l'identifiant du courrier s'il y en a un ; un compte de plus par personne qui partage un carnet ou un agenda ;
  aucun compte si aucun service n'en ouvre.
* **Sans courrier** : ni téléversement, ni EventSource, ni WebSocket (`404`) ; les notifications ne
  suivent que le courrier.
* **Téléversement** : chiffré et rangé en flux, corps limité à 50 000 000 octets (et à la taille d'un
  message), contrôlé sur la longueur annoncée puis pendant la lecture (`413`) ; 4 à la fois par
  compte, à part des requêtes (`429`, `maxConcurrentUpload`) ; coupé après 30 s sans octet ou
  10 minutes ; `507` sans place. Un envoi refusé ou coupé ne laisse ni fiche ni fichier. Le type
  annoncé est gardé, jamais cru.
* **Téléchargement** : déchiffré et décodé en flux, longueur annoncée. Un segment altéré coupe la
  réponse, jamais ne la finit ; dès le premier segment, `503`. Un contenu absent ou d'un autre compte
  répond le même `404`. Le contenu vient d'inconnus : toujours une pièce jointe
  (`Content-Disposition: attachment`), `nosniff`, `Content-Security-Policy: default-src 'none'; sandbox`.
* **Limites** : corps de 10 000 000 octets et 16 appels (erreurs `limit` de la RFC 8620) ; par compte,
  600 requêtes par minute et 4 à la fois (`429`) ; requête et réponse d'un même appel dans
  `max_response_bytes`, réservés sur le budget du nœud (`503` s'il est épuisé). Une réponse de plus de
  64 Kio suit le client et est abandonnée comme celles de DAV.
* **Envoi** : même antivirus, même file et mêmes limites que les ports 587 et 465 ; il part quand un
  nœud a `[outbound]`.
* **Notifications** : règles et repli dans [`lyxal_mail`](../../crates/lyxal_mail/README.md), « temps
  réel JMAP ». Une place par connexion, EventSource et WebSocket ensemble : `streams_per_account` (10) et
  `streams_per_person` (20, toutes organisations) répondent `429`, `streams_per_node` (2 000) `503`.
  64 Kio réservés par connexion. Places et mémoire sont rendues à toute fin, panique comprise.
* **Application fermée** : `push = true`, avec `push_contact` (`mailto:` ou `https:`, remis aux services push) et,
  au besoin, `push_hosts` (20 noms exacts ajoutés aux services de Google, Mozilla, Apple et Microsoft).
  Coupé par défaut : des requêtes partent vers ces services. Règles :
  [`lyxal_mail`](../../crates/lyxal_mail/README.md), « notifications application fermée ».
* **Retour de tous les clients** après un redémarrage : 16 ouvertures avancent à la fois ; une
  ouverture qui attend 5 s, ou qui dure 20 s, reçoit `503`. `Retry-After` est tiré au hasard entre 5 et 60 s, et le
  `retry:` d'EventSource entre 1 et 15 s.
* **EventSource** : `id:` seul à l'ouverture, `Last-Event-ID` accepté, `ping` de 30 à 300 s ; avec
  `ping=0`, une ligne de commentaire toutes les 60 s révèle un client parti.
* **WebSocket** : HTTP/1.1 seulement (`426` sinon), sous-protocole exigé (`400`), `Origin` refusé (`403`),
  aucune compression. Mêmes méthodes, mêmes bornes et même cadence que `POST`, comptées ensemble. 8
  messages sans réponse au plus, puis la connexion n'est plus lue ; un message entier en 30 s. Refus d'une
  requête : `RequestError`, sans fermer. Un message est compté sur le budget du nœud avant d'être reçu.
  Tout message compte dans la cadence, même illisible. Au-delà, il est refusé sans être lu, donc avec
  `requestId` nul : écart voulu à la RFC 8887 §4.3.4, qui demande de rendre l'identifiant donné.
* **Fin d'un WebSocket** : `1008` droits perdus ou message inachevé, `1001` arrêt du nœud, `1002` trame
  fautive, `1003` trame binaire, `1007` texte faux, `1009` message trop grand, `1013` mémoire épuisée ou
  droits invérifiables. À l'arrêt, les requêtes en cours finissent d'abord.
* **Journal et mesures** : comme DAV, sous `mail.https.jmap` (dont `submissions.*`, `push.*` : ouvertes, refus par borne, fins par cause, changements envoyés et leur retard ; `changes.*`, `jmap_push.*`, `contacts.*`, `calendars.*`) ; jamais le compte, l'adresse demandée,
  un identifiant ni un contenu.

Code : `src/jmap/`, `src/web/`.

## 5. TLS et PROXY

### 5.1. Modes par écoute (décision G7)

| Mode | Protocoles permis | Ports usuels |
| :--- | :--- | :--- |
| `implicit` (TLS dès la connexion, RFC 8314) | `submission`, `imap`, `pop3` | 465, 993, 995 |
| `starttls` (mise à niveau en session, RFC 3207 et équivalents) | tous | 25, 587, 143, 110, 4190 |
| `none` | `smtp` seulement (réception des autres serveurs, où STARTTLS reste facultatif pour l'expéditeur) | 25 |

Une configuration `rustls::ServerConfig` par écoute chiffrée, construite par
`lyxal_crypto::tls_server_config` seulement (règle 10 du §11.3 : fournisseur `aws-lc-rs`, TLS
1.2 et 1.3 ou 1.3 seul selon `tls_min_version`, pas de 0-RTT, pas de certificat client), sur le
**même** magasin de certificats pour toutes les écoutes ; poignée de main par
`tokio_rustls::TlsAcceptor` (hôte seulement), sous `tls.handshake_timeout_seconds`. **ALPN** par
écoute : `imap`, `pop3`, `managesieve` ; un client qui annonce un autre nom (par exemple `h2`)
est refusé par une alerte TLS, ce qui bloque les attaques qui font passer une connexion d'un
protocole vers un autre. SMTP et la soumission n'ont pas de nom ALPN enregistré : aucun n'est
annoncé (un client sans ALPN est accepté partout).

La session reçoit l'état TLS (`TlsState::Plain`, `Implicit` ou `Upgraded`, avec version, suite,
nom SNI et ALPN). Sur une écoute `starttls`, `Session::start_tls(pending_input)` fait la mise à
niveau (`HostTlsUpgrade`, même accepteur et même délai) ; **toute entrée déjà lue** après la
commande STARTTLS est refusée (`NetError::PipelinedBeforeTls`, connexion fermée : injection de
commandes en clair) ; sur une écoute `none`, ou une seconde fois, `NetError::TlsUnavailable`.

### 5.2. Certificats (décision G8)

Fichiers PEM lus par l'hôte (`lyxal_crypto` ne lit aucun fichier) : un certificat par défaut
(client sans SNI, nom inconnu, adresse IP) et des certificats par nom (nom exact ou joker d'un
niveau, `*.exemple.fr`), chaîne de 64 Kio et clé de 16 Kio au plus, clé non chiffrée. Un
certificat qui ne couvre pas un de ses noms est refusé. **Le fichier de clé ne doit être lisible
ni par le groupe ni par les autres comptes** (mode `& 0o077` nul, Unix ; liens symboliques suivis,
ceux de certbot compris) ; la clé est lue dans un `SecretBytes` et n'apparaît jamais au journal.

Le worker `lyxal_mail:mail.tls_reload` (criticité `Optional`) relit les fichiers toutes les
`tls.reload_interval_seconds` ; un couple (chaîne, clé) dont l'empreinte BLAKE3 a changé est
rechargé et **remplace l'ancien à chaud** : les nouvelles poignées de main voient le nouveau
certificat, les connexions ouvertes gardent l'ancien. Un couple invalide (fichier illisible,
PEM faux, clé qui ne correspond pas, nom non couvert, droits trop larges) est **ignoré** :
l'ancien reste en service, l'erreur est journalisée avec le code
`GROUPWARE_TLS_CERTIFICATE_INVALID` à chaque relecture, et la sonde passe à « dégradé » jusqu'au
prochain passage sans erreur. Pas de signal `SIGHUP` (un seul mécanisme). Certificats du
coffre-fort et ACME : lot 13.

### 5.3. PROXY protocol (décision G9)

Derrière un répartiteur de charge (HAProxy, répartiteur d'un hébergeur), `proxy_networks` déclare
ses réseaux par écoute. Depuis ces réseaux, l'en-tête PROXY v1 (texte) ou v2 (binaire) est
**exigé**, lu par `proxy-header` sous `limits.proxy_header_timeout_seconds` (5 s, de 1 à 60) ;
absent, illisible, hors délai ou d'un transport autre que TCP : fermeture. Ailleurs, il n'est
**jamais lu** (un client ne choisit pas son adresse : l'en-tête reste une donnée du protocole).
L'adresse source de l'en-tête devient l'adresse du client (`ConnectionInfo.remote`,
`via_proxy = true`), sur laquelle s'appliquent listes et limites ; la destination devient
l'adresse locale ; une IPv4 transportée en IPv6 est ramenée à l'IPv4. En-tête `LOCAL` ou
`UNKNOWN` (sonde du répartiteur) : adresse de la connexion gardée. Le PROXY se place avant le TLS
(répartiteur en mode TCP).

Le port HTTP suit la même règle avec `http.proxy_networks`, puis la poignée de main TLS si
`http.tls` (`lyxal_host::http::serve_prepared`) ; l'adresse de l'en-tête est celle que voient
les routes. `X-Forwarded-For` n'est pas lu : les routes de santé n'utilisent pas l'adresse du
client.

## 6. Limites (décisions G10, G11)

| Réglage | Défaut | Bornes |
| :--- | -: | :--- |
| `max_connections` (par écoute, surchargeable par écoute) | 4 096 | 1 à 65 536 |
| `connections_per_network` (ouvertes : `/32`, `/26`, `/21` ; IPv6 `/64`, `/48`, `/32`) | 30 / 90 / 270 | 1 à 100 000 |
| `connections_per_minute` (mêmes niveaux) | 300 / 900 / 2 700 | 1 à 1 000 000 |
| `max_tracked_networks` (par fenêtre ; au-delà, refus) | 100 000 | 1 000 à 10 000 000 |
| `memory_budget_bytes` | 512 Mio | 64 Mio au moins |
| `connection_base_bytes` | 64 Kio | 4 Kio à 16 Mio |
| `drain_seconds` | 30 | 1 à 300 |
| `proxy_header_timeout_seconds` | 5 | 1 à 60 |

Le budget a deux classes (réception SMTP, lecture), chacune gardant un quart du budget : les
connexions réservent dans la classe « lecture », soit trois quarts du budget au plus.

**Limite connue** : les compteurs sont en mémoire, **par nœud**, partagés par les écoutes du
nœud. Avec plusieurs nœuds derrière un répartiteur, les limites s'additionnent. Seuls les
bannissements sont partagés, par la liste de blocage de l'installation en base (§4 bis) ; les
limites propres à SMTP (messages par session, par minute et par réseau, erreurs, délais) sont
dans la section `[smtp]` (§3).

## 7. Santé, mesures, journal

* Port HTTP (`127.0.0.1:8090` par défaut) : `/live` (`204`), `/ready` (`204` ; `503` au démarrage,
  à l'arrêt, et quand aucune connexion de la session système ne répond à la sonde), `/health` (`host` : composants `groupware`, `database`, `http`, `person_sessions` ; `modules` :
  sondes du runtime, sans message interne ; `503` si un module est en panne) — mêmes routes que
  `lyxal-server`, par `lyxal_host` ; `/metrics` (JSON) : par écoute, connexions servies,
  ouvertes, plafond, refus par raison (en-têtes PROXY refusés compris), connexions venues par
  PROXY, poignées de main TLS en échec, sessions en échec, erreurs d'acceptation ; budget mémoire
  utilisé ; réseaux suivis ; certificats (nombre, rechargements réussis et refusés, état
  « dégradé ») ; réception SMTP (`mail.smtp`, §4 bis, avec les rapports reçus) ; dépôt
  authentifié, IMAP, POP3, ManageSieve et envoi (`mail.submission`, `mail.imap`, `mail.pop3`,
  `mail.managesieve`, `mail.outbound`, ce dernier avec MTA-STS, DANE, ARC, `REQUIRETLS` et le
  registre des rapports à émettre) ; écoute HTTPS et DAV (`mail.https`, §4 duodecies) ; rapports
  émis (`mail.reports_sent`, §4 nonies). Aucune
  adresse IP, aucun domaine.
* **Sessions des personnes** (`lyxal_host::persons`) : chaque connexion IMAP, POP3, ManageSieve et de
  dépôt garde une session de la base, chaque requête DAV et JMAP en prend une. Toutes les places
  prises, le client l'apprend tout de suite et garde sa connexion : `NO [LIMIT]` (IMAP),
  `-ERR [SYS/TEMP]` (POP3), `NO (TRYLATER)` (ManageSieve), `454 4.7.0` (dépôt), `503` (DAV et JMAP).
  Mesures `person_sessions` (connexions, places, refus, connexions remplacées), et `auth.full`,
  `auth_refused.full` ou `logins.full` par protocole. `/health` : `person_sessions` « dégradé » à
  80 % des places, puis 5 minutes après un refus.
* Sonde de `lyxal_mail` (une seule par module : `MailListenersHealthCheck` composée avec
  `MailHealthCheck`) : d'abord le service du courrier (« malade » si ses réglages sont
  illisibles, « dégradé » sans support de stockage ou sans clé maîtresse, antivirus configuré
  injoignable, DNS en panne sur le nom témoin `smtp.hostname`, ou quand aucun nœud
  `lyxal_server` vivant n'est listé dans `runtime_node` depuis plus de 10 minutes : message
  « aucun nœud lyxal_server vivant… », §9), puis les écoutes
  (« dégradé » si le dernier rechargement des certificats a échoué, au-delà de 90 % du budget
  mémoire ou du plafond d'une écoute ; « malade » porté par la supervision des workers). Sondes
  de `lyxal_secrets`, `lyxal_storage` et `lyxal_scheduler` comme dans `lyxal-server`.
* Journal (décision G13) : écoute démarrée et arrêtée (adresses locales, protocole, mode TLS),
  refus (raison et **réseau masqué** : IPv4 `/24`, IPv6 `/48`, par `lyxal_host::net::log_network`),
  poignée de main en échec (catégorie de l'erreur, réseau masqué), certificat chargé ou rechargé
  (noms couverts, empreinte BLAKE3 de la chaîne, jamais la clé).
  L'adresse complète n'est écrite qu'au niveau `debug` et avec `log_client_ip = "full"`. Jamais
  d'adresse e-mail, d'identifiant, de contenu ni d'octets reçus.

## 8. Erreurs (`error/groupware.surql`)

Master data rejouable (`IF !record::exists(...) THEN (CREATE ...) END;`), traductions fr / en,
installées avec le socle (hors empreinte du socle), contrôlées contre `src/error.rs` par un test :

| Code | Cas |
| :--- | :--- |
| `GROUPWARE_CONFIGURATION_INVALID` | Configuration absente, illisible ou incohérente |
| `GROUPWARE_DATABASE_UNAVAILABLE` | Base injoignable ou sonde en échec |
| `GROUPWARE_MODULE_INSTALL_FAILED` | Installation d'un module hébergé impossible |
| `GROUPWARE_BIND_FAILED` | Port de courrier ou port HTTP indisponible |
| `GROUPWARE_TLS_CERTIFICATE_INVALID` | Certificat illisible ou invalide, nom non couvert, clé lisible par d'autres comptes : arrêt au démarrage ; au rechargement, l'ancien reste et la santé passe à « dégradé » |
| `GROUPWARE_MASTER_KEY_MISSING` | Aucune clé maîtresse du coffre-fort alors qu'un bucket chiffré existe dans la base : arrêt après l'installation des modules, rien n'est démarré |
| `GROUPWARE_APPLICATION_KEY_MISSING` | Protocole à mot de passe d'application (dépôt, IMAP, POP3, ManageSieve, DAV, JMAP) activé sans la clé applicative de `lyxal-server` : arrêt avant l'installation des modules |
| `GROUPWARE_DAV_BAD_REQUEST` | Requête DAV illisible (`400`) |
| `GROUPWARE_DAV_UNAUTHORIZED` | Connexion DAV refusée, quelle que soit la raison (`401`) |
| `GROUPWARE_DAV_RATE_LIMITED` | Trop de requêtes DAV pour ce compte (`429`) |
| `GROUPWARE_DAV_TOO_LARGE` | Corps de plus de 1 Mio, ou de 20 Mio à importer (`413`), trop d'adresses (`403`) |
| `GROUPWARE_DAV_UNAVAILABLE` | Mémoire, base ou clés indisponibles (`503`) |
| `GROUPWARE_PERSON_SESSIONS_FULL` | Plus de place pour la session d'une personne, en DAV et en JMAP (`503`, `Retry-After: 30`) |
| `GROUPWARE_API_FORBIDDEN` | Import dans un agenda ou un carnet que la personne lit seulement (`403`) |
| `GROUPWARE_API_NOT_FOUND` | Adresse de `/api/v1/` inconnue, ou hors des droits du mot de passe (`404`) |
| `GROUPWARE_API_MEDIA_TYPE` | Type du fichier à importer absent ou refusé (`415`) |
| `GROUPWARE_API_TIMEOUT` | Fichier à importer non reçu en 2 minutes (`408`) |
| `GROUPWARE_JMAP_BAD_REQUEST` | Requête JMAP illisible (`400`) |
| `GROUPWARE_JMAP_UNAUTHORIZED` | Connexion JMAP refusée, quelle que soit la raison (`401`) |
| `GROUPWARE_JMAP_RATE_LIMITED` | Trop de requêtes JMAP pour ce compte (`429`) |
| `GROUPWARE_JMAP_TOO_LARGE` | Requête JMAP au-delà d'une borne (`400`, type `limit`), ou réponse (`413`) |
| `GROUPWARE_JMAP_UNAVAILABLE` | Mémoire, base ou contenu indisponibles (`503`) |
| `GROUPWARE_DNS_UNAVAILABLE` | Écoute `smtp` déclarée, mais résolveur DNS impossible à construire (configuration DNS du système illisible, aucun serveur) : arrêt avant l'installation des modules |
| `GROUPWARE_SHUTDOWN_SIGNAL_FAILED` | Signal d'arrêt indisponible |
| `GROUPWARE_TELEMETRY_INIT_FAILED` | Journal non initialisé |

Une erreur du runtime garde son code `RUNTIME_*`. Les erreurs du transport (`NetError` de
`lyxal_mail`) restent internes : jamais renvoyées à un client ni écrites en base. Les codes
`MAIL_*` de la réception ne sont jamais rendus à un serveur expéditeur : la session SMTP les
traduit en réponses SMTP.

## 9. Exploitation

* **Ports privilégiés** (25, 143, 993…, décision G14) : le programme tourne sous un compte sans
  droits, avec la capacité `CAP_NET_BIND_SERVICE` donnée par systemd
  (`AmbientCapabilities=CAP_NET_BIND_SERVICE`) ou par le conteneur ; aucun changement
  d'utilisateur dans le code.
* **Même commit que `lyxal-server`** : deux binaires d'un autre commit installeraient des
  releases différentes sous le même numéro (`RUNTIME_RELEASE_CHECKSUM_MISMATCH`) et l'un des deux
  verrait le socle « dégradé ».
* **Même clé maîtresse et mêmes supports que `lyxal-server`** (décision M13) : sections
  `[secrets]` et `[storage]` communes aux deux hôtes (`lyxal_host::services`), aux mêmes valeurs
  (préfixes `LYXAL__` et `LYXAL_GROUPWARE__`) : la clé maîtresse du coffre-fort (perdue :
  courrier illisible ; ses procédures de sauvegarde sont celles de `lyxal_secrets` ; absente
  alors qu'un bucket chiffré existe : refus de démarrer, `GROUPWARE_MASTER_KEY_MISSING`) et les
  supports nommés (disque partagé ou S3).
* **`lyxal-server` sur la même base, exigence d'exploitation** : `lyxal-groupware` ne fonctionne
  pas seul. Les tâches `storage.cleanup` (octets des messages effacés retirés des supports,
  préfixes des buckets supprimés) et `secrets.maintenance` (rotation des clés « fichiers » des
  organisations, rescellement des clés des fichiers) ne sont exécutées que par les nœuds de
  `lyxal-server`. Sans lui, rien n'est perdu, mais les octets s'accumulent et une clé retirée
  n'est jamais rescellée : la sonde de `lyxal_mail` passe à « dégradé » quand aucun nœud
  `lyxal_server` vivant (battement de moins de 30 s dans `runtime_node`) n'a été vu par ce nœud
  depuis plus de 10 minutes, et le redevient sain au premier battement vu.
* **Port 25 (réception SMTP)** : `smtp.hostname` est le nom du MX du domaine et celui du DNS
  inverse de l'adresse publique ; certains hébergeurs bloquent le port 25 entrant. Résolveur DNS :
  un résolveur récursif local (Unbound ou équivalent) est recommandé (les résolveurs publics
  limitent les requêtes). Mise en service progressive : `smtp.dmarc_enforce = false` donne les
  résultats DMARC sans les appliquer. Vérification : `swaks --to adresse@domaine --server hôte`
  ou `openssl s_client -connect hôte:25 -starttls smtp`. Liste de blocage : entrées manuelles par
  `fn::mail_block_create` (`mail.installation.manage`), relues par chaque nœud en 30 s au plus.
* **Certificats** : fichier de clé en mode 0600 ou 0400, propriété du compte du service ;
  vérification par `openssl s_client -connect hôte:993 -servername mail.exemple.fr` (TLS
  implicite) ou `openssl s_client -connect hôte:587 -starttls smtp` (STARTTLS).
* Liste de mise en production : [`docs/PRODUCTION-CHECKLIST.md`](docs/PRODUCTION-CHECKLIST.md).
* Image : `Dockerfile` (compte `lyxal` sans droits, port de santé 8090 ; ports de courrier à
  publier selon la configuration).

## 10. Vérification

```bash
cargo test -p lyxal-groupware
# Essai à deux hôtes sur un serveur SurrealDB réel (lancé par scripts/ci/test_all.sh)
cargo test -p lyxal-groupware -- --ignored --exact two_hosts::groupware_beside_lyxal_server_on_a_remote_server
# Mesures de DAV (mêmes variables LYXAL_SURREAL_*)
cargo test -p lyxal-groupware --test it dav_measures -- --ignored --nocapture
# Mesures de JMAP (LYXAL_JMAP_MESSAGES : messages de la boîte, 5 000 par défaut)
cargo test -p lyxal-groupware --test it jmap_measures -- --ignored --nocapture
```

Essais : configuration (fichiers livrés, préfixe `LYXAL_GROUPWARE__`, chaque refus) ; écoutes
sur de vraies sockets (refus poli par protocole, plafond, limites par réseau partagées entre
écoutes, cadence, réseaux exemptés, listes, budget épuisé, journal sans adresse complète) ;
TLS implicite (TLS 1.2 et 1.3, certificat par nom et par défaut, ALPN négocié et ALPN étranger
refusé, version minimale, poignée de main hors délai, refus sans poignée de main) ; STARTTLS par
un protocole d'essai (mise à niveau, injection refusée, écoute sans STARTTLS, poignée de main en
échec) ; PROXY v1 et v2 (réseau déclaré ou non, en-tête absent ou hors délai, limites appliquées
à l'adresse de l'en-tête) ; rechargement à chaud (nouveau certificat, connexion ouverte
inchangée, fichier invalide écarté puis corrigé, worker de relecture, clé lisible par d'autres
refusée, nom non couvert refusé) ;
sessions des personnes sur un vrai serveur SurrealDB (`person_sessions` : 600 sessions IMAP à la fois,
une connexion à la base coupée puis une autre muette, refus nommé de chaque protocole) ;
cycle de vie complet (santé, mesures, arrêt avec drainage, session qui ignore l'arrêt abandonnée
au délai, port déjà pris) ; services du courrier (`mail_service` : démarrage avec clé maîtresse
et support disque, sonde saine, dépôt puis lecture d'un message chiffré sur le disque,
maintenance exécutée par le planificateur, planification non recréée au redémarrage, aucun
événement `storage.object.*` ; sans clé : sonde « dégradé » et dépôt refusé à réessayer ; sans
clé et avec un bucket chiffré en base : démarrage refusé, `GROUPWARE_MASTER_KEY_MISSING`, aucun
nœud inscrit, puis démarrage avec la clé) ; réglages du coffre-fort et du stockage (clés
refusées dans les fichiers, supports, antivirus, exécuteurs, support du courrier) ; réception
SMTP (`smtp_reception` : message envoyé par le client `lettre` puis lu par le service du
courrier, en-têtes ajoutés, événement sans adresse, mesures ; relais refusé ; réseau de la liste
de blocage refusé à l'acceptation ; STARTTLS réel par `openssl s_client -starttls smtp` et message
marqué `ESMTPS` ; réglages `[smtp]` et `[dns]`) ; dépôt authentifié (`submission` : ports 587
en STARTTLS et 465 en TLS implicite par le client TLS de `lyxal_crypto`, `AUTH` et `MAIL` refusés
avant TLS, mauvais mot de passe et mot de passe sans `mail.send` refusés (`535`), trois échecs
(`421`), usurpation de `MAIL FROM`, de `From` et de `Sender` refusée, destinataire inconnu de
l'installation refusé, envoi inscrit dans la file (`queued`, fichier chiffré relu : `Bcc` retiré,
`Date` et `Message-ID` ajoutés, `Received` sans adresse IP), limite de destinataires de
l'organisation, panne de la base (`451`, rien en file), mesures ; démarrage refusé sans clé
applicative) ; POP3 (`pop3` : ports 110 en `STLS` et 995 en TLS implicite par le client TLS de
`lyxal_crypto`, `USER` refusé avant TLS, mot de passe sans `mail.mailbox.access` refusé,
`USER` / `PASS` et `AUTH PLAIN`, message remis par le service puis relu par `RETR` (bourrage),
`UIDL` stable entre deux sessions, `DELE` et `QUIT` effaçant le message, mesures ; démarrage
refusé sans clé applicative ; réglages de `[pop3]` bornés) ; ManageSieve (`managesieve` : port
4190 en `STARTTLS` par le client TLS de `lyxal_crypto`, authentification refusée avant TLS, mot
de passe sans `mail.mailbox.access` refusé, script rangé par un littéral `{n+}`, activé, listé,
relu, script invalide refusé par sa ligne, suppression du script actif refusée, mesures ;
démarrage refusé sans clé applicative ; réglages de `[managesieve]` bornés) ; **deux hôtes** avec le vrai `lyxal-server`
(décision G16) sur base embarquée et sur `ws://` ; bout en bout du binaire (démarrage, routes
HTTP, accueil SMTP et relais refusé, arrêt par SIGTERM). Les essais n'interrogent jamais le vrai
DNS : un serveur DNS d'essai (réponse « n'existe pas » à toute question) est désigné par `[dns]`.

Les essais TLS utilisent le client `openssl s_client` (outil OpenSSL requis sur la machine
d'essai) : le garde-fou C12 refuse toute configuration `rustls`, même cliente, hors de
`lyxal_crypto`. Certificats d'essai : ceux de `lyxal_crypto`
(`crates/lyxal_crypto/tests/fixtures/tls_test_only/`, réservés aux tests), copiés par chaque
essai dans un dossier temporaire avec des clés en mode 0600 ; chaînes vérifiées à date fixe
(`-attime`, 1er janvier 2027).
