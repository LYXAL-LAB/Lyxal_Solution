# Checklist de mise en production

- [ ] identifiants SurrealDB fournis par `LYXAL__DATABASE__USERNAME` et `LYXAL__DATABASE__PASSWORD` (aucun dans les TOML) ;
- [ ] compte SurrealDB non-root, avec le droit de définir la base de son espace de noms : l'hôte
      passe la base en mode strict au démarrage (`DEFINE DATABASE … STRICT`, décision L31) ;
      `/health` : `lyxal_connect` sans « base hors mode strict » ;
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
      `fn::connect_app_create` (sorte `oauth_client`, consommateur `lyxal_connect`) ;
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
- [ ] endpoints `/live`, `/ready`, `/health` supervisés ;
- [ ] arrêt `SIGTERM` testé ;
- [ ] dépendances auditées avec `cargo audit` ;
- [ ] licences contrôlées avec `cargo deny` ;
- [ ] doublons inspectés avec `cargo tree -d` ;
- [ ] tests du workspace exécutés ;
- [ ] binaire reproductible et signé ;
- [ ] version renseignée (le `CHANGELOG.md` est créé à la première version livrée, `AGENTS.md` §0).
