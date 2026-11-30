# Feuille de route — `lyxal_infra`

Évolutions à venir. L'état actuel est décrit par le [`README.md`](README.md). Aucune évolution
ne démarre sans `implementation_plan.md` validé par le CTO (`.agents/AGENTS.md` §3).

| Lot | Contenu |
| :-: | :--- |
| **Essais réels** | Sur le compte Scaleway du CTO : essai du compte, zone en observation puis gérée, conflit SPF, suppression et modification humaines, clé révoquée, limites réelles (`429`, `Retry-After`, atomicité d'un `PATCH`, garantie éventuelle qu'un `503` d'un `PATCH` n'a rien appliqué (aujourd'hui traité comme une issue inconnue, jamais rejoué), TXT de plus de 255 octets, nom de l'apex, identifiant conservé par `set`), jeux de droits IAM (le plus fin pour le DNS ; `DomainsDNSFullAccess` permet-il un achat ? ; lecture des Instances et nom inverse) ; courrier : domaine de la sous-zone d'essai, MX, SPF, DMARC et deux DKIM publiés, clés activées par `lyxal_mail`, message vers Gmail avec DKIM `pass` ; DNS inverse et inventaire sur une Instance avec une IP flexible : `waiting_forward` tant que l'`A` manque, puis nom inverse réglé et vu par le DNS inverse public, serveur, adresses et `smtp_blocked` exacts avant et après « Enable SMTP » dans la console, nom inverse par défaut réel (suffixes reconnus), adresse suivie d'un préfixe IPv6 routé, champs réels des API Instance et IPAM (pagination, `reverse` à `null`). Points d'entrée : `live_scaleway_read_only` et `live_scaleway_full_cycle` (observation, écriture groupée, idempotence, publication sur les serveurs faisant autorité, TXT long, conflit avec une ligne humaine, retrait ; variables `LYXAL_INFRA_LIVE_*`), à lancer sur une Instance par `tests/live/run_on_instance.sh` ; à étendre à la modification et à la suppression humaines, au conflit SPF, à la clé révoquée et à l'inventaire |

Points ouverts, à trancher par le CTO :

* **Forme canonique d'une IPv6** : aucune primitive de `lyxal_core` ne met une adresse IPv6 en
  forme compressée (RFC 5952) ; la déclaration n'en contrôle que la validité et la casse. Une
  valeur déclarée non compressée (`2001:db8:0:0::1`) ne serait jamais égale à la valeur
  canonique relue chez l'hébergeur (l'adaptateur la compresse) : le plan de la zone l'ajouterait
  à chaque passe, et `fn::infra_ip_reverse_declare` rend `INFRA_IP_NOT_FOUND`. Besoin
  d'extension du Core signalé (par exemple `fn::sanitize_ip`), non contourné localement. La
  vérification DNS, elle, compare en forme compressée des deux côtés.
* **Coût de la photo d'une grande zone** : 5 000 lignes contrôlées une par une par
  `fn::validation_fields_execute` prennent environ 9 s (serveur) à 21 s (moteur embarqué des
  essais) par passe sans changement ; le plan lui-même est rapide (0,4 s). Si la mesure réelle
  l'impose, le contrôle par lots (`fn::validation_checks_report`, `.agents/AGENTS.md` §5.7.8)
  demande une décision du CTO.
* **Identifiant après `set`** : le faux fournisseur garde l'identifiant de la ligne remplacée ;
  si Scaleway en attribue un nouveau, la passe suivante note une disparition (`drift_deleted`)
  et rattache la nouvelle ligne par sa marque, sans écriture en double. À relever aux essais
  réels ; le contrat `ApplyOutcome` ne prend aujourd'hui l'identifiant rendu que pour un ajout.
* **Accès des organisations aux zones de l'installation** : une déclaration du courrier porte
  l'organisation du domaine ; une zone qui ne la nomme pas dans `tenants` la refuse
  (`INFRA_RECORD_TENANT_REFUSED`, noté par le courrier en `refused`). Pour un domaine de
  courrier d'une organisation dans une zone de la plateforme, l'administrateur ajoute
  l'organisation à `tenants` ; un réglage « toutes les organisations » n'existe pas (prudence).
* **Événement `infra.record.published`** : le courrier relit l'état par
  `fn::infra_records_status` à chaque passage de `mail.dkim_provision` (10 min) ; il pourra
  consommer l'événement pour activer ses clés aussitôt.
* **Plusieurs zones de disponibilité par compte** : l'inventaire ne lit que la zone et la région
  des réglages du compte (`default_zone`, `default_region`) ; un second compte sur la même clé
  couvre une autre zone. Une liste de zones dans les réglages du compte viendrait avec un besoin
  réel.
* **Événements de l'inventaire** : aucun en V1 (nom inverse publié, conflit, blocage SMTP) ;
  `lyxal_notification` pourra prévenir l'administrateur quand ils existeront.
* **Nœud du courrier** : l'administrateur déclare à la main les adresses qui portent
  `lyxal-groupware` (`fn::infra_ip_update`) ; une déclaration par le nœud lui-même (son adresse
  publique) viendrait d'un plan de l'hôte.
* Reportés par le plan (§13) : MTA-STS et TLS-RPT, défi ACME DNS-01, défi `_lyxal-challenge`,
  fournisseurs OVHcloud et Bunny DNS, domaines externes, rotation automatique de la clé,
  comptes par organisation, DNSSEC et TLSA, écran d'administration et routes `/infra/*` ; achat
  et gestion des noms de domaine dans un module dédié (décision du CTO sur I18) ; création et
  suppression de serveurs (I20) ; ouverture du port 25 (impossible par API, procédure humaine).
