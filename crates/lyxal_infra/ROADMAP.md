# Feuille de route — `lyxal_infra`

Évolutions à venir. L'état actuel est décrit par le [`README.md`](README.md) ; le plan validé par
le CTO est [`implementation_plan.md`](implementation_plan.md) (découpage : §11). Aucune évolution
hors de ce plan ne démarre sans `implementation_plan.md` validé par le CTO
(`.agents/AGENTS.md` §3).

| Lot | Contenu |
| :-: | :--- |
| **Essais réels** | Sur le compte Scaleway du CTO (plan §10.1) : essai du compte, zone en observation puis gérée, conflit SPF, suppression et modification humaines, clé révoquée, limites réelles (`429`, `Retry-After`, atomicité d'un `PATCH`, garantie éventuelle qu'un `503` d'un `PATCH` n'a rien appliqué (aujourd'hui traité comme une issue inconnue, jamais rejoué), TXT de plus de 255 octets, nom de l'apex, identifiant conservé par `set`), jeux de droits IAM ; courrier (lot 2) : domaine de la sous-zone d'essai, MX, SPF, DMARC et deux DKIM publiés, clés activées par `lyxal_mail`, message vers Gmail avec DKIM `pass`. Point d'entrée : l'essai `live_scaleway_read_only` (lecture seule, variables `LYXAL_INFRA_LIVE_*`), à étendre aux écritures sur la sous-zone d'essai |
| **3** | DNS inverse et inventaire (plan §9) : trait `HostingProvider` et adaptateur Instances / IPAM, tables `infra_ip`, `infra_server`, `fn::infra_ip_reverse_declare`, `fn::infra_ip_list`, `fn::infra_server_list`, codes `INFRA_IP_*`, tâche `infra.inventory`, lecture du blocage SMTP |

Points ouverts, à trancher par le CTO :

* **Forme canonique d'une IPv6** : aucune primitive de `lyxal_core` ne met une adresse IPv6 en
  forme compressée (RFC 5952) ; la déclaration n'en contrôle que la validité et la casse. Une
  valeur déclarée non compressée (`2001:db8:0:0::1`) ne serait jamais égale à la valeur
  canonique relue chez l'hébergeur (l'adaptateur la compresse) : le plan l'ajouterait à chaque
  passe. Besoin d'extension du Core signalé (par exemple `fn::sanitize_ip`), non contourné
  localement. La vérification DNS, elle, compare en forme compressée des deux côtés.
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
  consommer l'événement pour activer ses clés aussitôt (plan §8.1).
* Reportés par le plan (§13) : MTA-STS et TLS-RPT, défi ACME DNS-01, défi `_lyxal-challenge`,
  fournisseurs OVHcloud et Bunny DNS, domaines externes, rotation automatique de la clé,
  comptes par organisation, DNSSEC et TLSA, écran d'administration et routes `/infra/*`.
