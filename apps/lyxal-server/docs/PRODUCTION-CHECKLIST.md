# Checklist de mise en production

- [ ] identifiants SurrealDB fournis par `LYXAL__DATABASE__USERNAME` et `LYXAL__DATABASE__PASSWORD` (aucun dans les TOML) ;
- [ ] compte SurrealDB non-root, avec le droit de définir la base de son espace de noms : l'hôte
      passe la base en mode strict au démarrage (`DEFINE DATABASE … STRICT`, décision L31) ;
      `/health` : `lyxal_connect` sans « base hors mode strict » ;
- [ ] **places des sessions des personnes** : une par requête en cours et par flux du fil de
      notifications ;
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
- [ ] TLS placé devant le serveur ou directement intégré ;
- [ ] CORS limité aux origines réelles ;
- [ ] `LYXAL_ENV=production` ;
- [ ] logs JSON activés ;
- [ ] sauvegarde SurrealDB testée ;
- [ ] migrations testées sur une copie de production ;
- [ ] limites de corps et de concurrence ajustées ;
- [ ] timeouts ajustés (dont `http.transfer_idle_timeout_seconds`, délai d'inactivité d'un
      transfert de fichier et d'écriture d'une connexion) ;
- [ ] sections `[secrets]` et `[storage]` identiques à celles de `lyxal-groupware` quand il
      partage la base (même clé maîtresse du coffre-fort, mêmes supports nommés) ; au moins un
      nœud `lyxal-server` toujours en service : il exécute `storage.cleanup` et
      `secrets.maintenance` pour toute la base, courrier compris ;
- [ ] pilotage de l'hébergeur (`lyxal_infra`, si une zone DNS lui est confiée) : application IAM
  Scaleway dédiée (`lyxal-infra`), politique limitée au seul projet des zones et des Instances :
  `DomainsDNSFullAccess` pour le DNS, plus la **lecture des Instances** (adresses IP, serveurs,
  groupes de sécurité) et le droit de régler le **DNS inverse** des adresses (Instances et IPAM)
  pour l'inventaire ; jamais la clé d'une personne ni une portée organisation ; clé saisie par
  l'administrateur lui-même dans le coffre-fort sous `infra/<clé du compte>` ; clé maîtresse du
  coffre-fort configurée ; `default_zone` et `default_region` du compte égales à celles des
  Instances à inventorier ; chaque zone rattachée d'abord en `observe`, plan relu, puis
  `managed` ; sortie vers `api.scaleway.com` et le DNS (port 53) permise ; `[infra]
  dns_servers` réglé si le système n'a pas de résolveur ; `/health` : `lyxal_infra` sans
  « inventaire(s) de compte en échec » (une clé sans droit sur les Instances laisse le DNS
  fonctionner, l'inventaire seul échoue) ;
- [ ] connecteurs (`lyxal_connect`) : réseau sortant de **SurrealDB** fermé (pas de
      `--allow-net` ; les appels sortants sont faits par l'hôte, `lyxal_outbound`) ;
      `connect.public_base_url` = domaine de la console (HTTPS), et
      `<public_base_url>/api/v1/connect/oauth/callback` inscrite comme adresse de retour dans
      chaque application OAuth (Google, Microsoft, Slack) ; secret client de chaque application
      rangé par l'administrateur dans le coffre-fort au chemin rendu par
      `fn::connect_app_create` (sorte `oauth_client`, seul consommateur `lyxal_connect`,
      visibilité `restricted` : c'est à cette condition que la suppression de l'application
      détruit aussi son secret client ; une fiche créée autrement est laissée dans le
      coffre-fort) ; clé privée de signature d'une application qui signe ses requêtes
      (Fintecture) remise par `PUT /api/v1/connect/apps/{id}/signing-key` ;
      `LYXAL__CONNECT__RUNNER_KEY` fournie par l'environnement (32 caractères tirés au hasard, la
      même pour tous les nœuds, jamais dans un fichier) : clé de l'accès sans droits
      `lyxal_connect_runner` (sans elle, aucune opération n'est exécutée : connexions par clé
      jamais activées, compte d'une autorisation Google ou Microsoft illisible) ; clé maîtresse
      du coffre-fort configurée (sinon aucun jeton n'est rangé) ; `connect.definition.publish`
      donné nommément aux seules personnes qui écrivent les connecteurs (jamais par un rôle
      d'office) ; `connect.worker` à aucun rôle ; sortie HTTPS permise vers les points OAuth et
      les API des fournisseurs (`accounts.google.com`, `oauth2.googleapis.com`,
      `www.googleapis.com`, `login.microsoftonline.com`, `graph.microsoft.com`, `slack.com`,
      `api.stripe.com`) et vers les seuls hôtes du connecteur HTTP générique déclarés dans
      `connect_settings.http_allowed_hosts` (vide par défaut : aucun) ;
- [ ] webhooks entrants (`lyxal_connect`) : `connect.public_base_url` joignable depuis
      Internet en HTTPS sur le chemin `/api/v1/connect/webhooks/` (adresses des points
      d'arrivée), sans session ni authentification devant (la signature fait foi), corps de
      1 Mio au moins accepté par le répartiteur ; adresse réelle de l'expéditeur transmise
      (`server.trusted_proxies` réglé, sinon le débit par IP vise le répartiteur) ; débits
      `connect.webhook_rate_per_ip` et `webhook_rate_per_address` adaptés au volume ; heure
      des nœuds synchronisée (NTP : horodatages signés refusés au-delà de 5 minutes) ;
      `LYXAL__CONNECT__RUNNER_KEY` présente (sans elle, aucun abonnement n'est créé ni
      renouvelé chez Google ou Microsoft) ; applications Slack : adresse de l'Events API
      = celle rendue par `POST /api/v1/connect/endpoints`, secret de signature saisi ; Stripe :
      clé restreinte avec le droit « Webhook Endpoints » pour la création par l'API, sinon
      point créé à la main et son secret saisi ; `/health` : `lyxal_connect` sans
      « abonnement(s) de webhook en retard » ni « webhook(s) refusé(s) » ; à la suppression
      d'une connexion, les abonnements de ses points d'arrivée sont supprimés chez le
      fournisseur avant la révocation du jeton : sortie HTTPS vers le fournisseur encore permise
      à ce moment, échecs lus au journal (`webhook.remote_delete`) et dans l'information de la
      sonde (« abonnement(s) non supprimé(s) chez le fournisseur ») ;
- [ ] déclencheurs par interrogation (`lyxal_connect`) : `LYXAL__CONNECT__RUNNER_KEY` présente
      sur les nœuds qui exécutent les passes (sans elle, le handler de `connect.poll` n'est pas
      inscrit et les abonnements attendent) ; planification `connect-poll` (chaque minute)
      présente et la file `default` servie ; sortie HTTPS permise vers les services interrogés
      (`www.googleapis.com` pour Gmail et l'Agenda) ; débit des connecteurs adapté au nombre
      d'abonnements (5 minutes par défaut et par abonnement) ; application Google en mode
      « test » ou vérifiée pour la portée `gmail.readonly` (portée restreinte) ; conservation de la
      boîte d'arrivée (`inbox_retention_days`) suffisante pour les abonnés ; `/health` :
      `lyxal_connect` sans « abonnement(s) d'interrogation en retard » ni « en échec répété » ;
- [ ] endpoints `/live`, `/ready`, `/health` supervisés ;
- [ ] arrêt `SIGTERM` testé ;
- [ ] dépendances auditées avec `cargo audit` ;
- [ ] licences contrôlées avec `cargo deny` ;
- [ ] doublons inspectés avec `cargo tree -d` ;
- [ ] tests du workspace exécutés ;
- [ ] binaire reproductible et signé ;
- [ ] version renseignée (le `CHANGELOG.md` est créé à la première version livrée, `AGENTS.md` §0).
