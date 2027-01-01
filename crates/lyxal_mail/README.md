# `lyxal_mail` — serveur de courrier

**État : socle courrier (lot 4 du programme courrier, réalisé), contrat réseau des sessions
(lot 3), réception SMTP (lot 5, réalisé : DNS, SPF, DKIM, DMARC, nom inverse, résolution des
destinataires, remise groupée et idempotente, liste de blocage, session SMTP entrante, chaîne de
remise) et envoi (lot 6, réalisé : file, envoi vers les MX, dépôt authentifié, DKIM, avis,
adresses de retour, transfert d'alias), IMAP (lot 8, réalisé : IMAP4rev2 et rev1 des ports 143 et
993, lecture, rangement, synchronisation rapide, veille, recherche, § « `lyxal_mail::login` et
`lyxal_mail::imap` ») ; publication DNS des domaines par `lyxal_infra` (lot 2 de
`lyxal_infra`, réalisé : MX, SPF, DMARC et clés DKIM déclarés par son contrat public SurrealQL, §
« État actuel : publication DNS ») ; recherche plein texte, tri, fils et POP3 (lot 9, réalisé :
socle SurrealQL de l'index, jetons et indexation, texte des pièces jointes, § « État actuel :
index plein texte » ; `SORT`, `THREAD`, `ESORT` et date de `Date` dans son fuseau, § « Tri et
fils » ; serveur POP3 des ports 110 et 995, § « État actuel : `lyxal_mail::pop3` » ; conformité
`imaptest` et clients POP3, mesures de bout en bout, § « Lot 9 : décisions du CTO et bilan ») ;
filtres Sieve, ManageSieve et réponse d'absence (lot 10, réalisé : socle SurrealQL, § « État
actuel : filtres Sieve » ; exécution des scripts à la réception, § « État actuel : filtres Sieve à
la réception » ; serveur ManageSieve du port 4190, § « État actuel : `lyxal_mail::managesieve` » ;
conformité Pigeonhole et clients ManageSieve, mesures de bout en bout, § « Lot 10 : décisions du
CTO et bilan ») ; rapports DMARC et TLS reçus (sous-lot 7a du lot 7, réalisé : adresses de
rapport réservées par domaine, `rua=` du DMARC publié et TXT `_smtp._tls`, lecture, rangement,
consultation et purge, § « État actuel : rapports reçus ») ; MTA-STS et collecte TLS (sous-lot
7b du lot 7, réalisé : politiques des domaines destinataires appliquées à l'envoi, cache partagé,
politique de nos domaines servie par l'hôte et publiée, résultats TLS de l'envoi comptés pour les
rapports TLS-RPT à émettre, § « État actuel : MTA-STS et collecte TLS ») ; rapports DMARC et TLS
émis (sous-lot 7c du lot 7, réalisé : résultats DMARC de la réception comptés, rapports
quotidiens écrits et remis par la file d'envoi ou en HTTPS, § « État actuel : rapports émis ») ; ARC (sous-lot 7d du lot 7, réalisé : chaînes vérifiées à la réception, dérogation DMARC pour les scelleurs de confiance, transferts et redirections scellés, § « État actuel : ARC ») ; DANE à l'envoi (sous-lot 7e du lot 7, réalisé : lectures validées au résolveur local qui valide DNSSEC, TLSA des MX vérifiés par `lyxal_crypto`, priorité sur MTA-STS, comptes TLS-RPT `tlsa`, § « État actuel : DANE à l'envoi ») ; `REQUIRETLS` et `TLS-Required: No` (sous-lot 7f du lot 7, réalisé : annonce et paramètre sous TLS, drapeau gardé par la file et recopié sur les transferts et les avis, envoi seulement vers un MX au nom validé en TLS vérifié qui annonce `REQUIRETLS`, § « État actuel : REQUIRETLS ») ; conformité hors ligne et mesures du lot 7 (lot 7 réalisé : cas
de Mox, suite ARC de ValiMail, objectifs mesurés, § « Lot 7 : décisions du CTO et bilan ») ; anti-spam
(lot 11, réalisé : règles, listes DNS désactivées par défaut, classifieur par organisation,
réputation et listes d'expéditeurs, quarantaine désactivée par défaut, § « État actuel :
anti-spam » et « Lot 11 : conformité et mesures »)).** Le module déclare ses tables, fonctions, gardes, erreurs `MAIL_*`, événements et
permissions (`manifest.toml`, `[resources]`) ; son service Rust reçoit le courrier d'Internet
sur le port 25 (session SMTP, refus dès `RCPT TO`, contrôles d'authenticité, politique DMARC,
antivirus), dépose un message brut (lecture MIME, écriture **chiffrée au repos** par
`lyxal_storage`, inscription), le relit en entier ou par plage, remet un message reçu à un compte
(ordre par compte dans le nœud, écriture groupée, événement `mail.message.received`) et fait la
maintenance (contenus abandonnés et libérés, effacements échus, fiches d'idempotence échues,
comptes supprimés). Envoi (lot 6) : SurrealQL de la file (sous-lot 6c) et worker d'envoi
(sous-lot 6d : MX, STARTTLS opportuniste, relais facultatif, route locale entre organisations,
signature et provisionnement DKIM, avis déposés dans la boîte de l'expéditeur, § « État actuel :
envoi » et « État actuel : worker d'envoi ») ; un module envoie par le contrat public de dépôt,
un logiciel de courrier par le dépôt authentifié des ports 587 et 465 (6e, § «
`lyxal_mail::submission` ») ; les avis reçus sur les adresses de retour, la règle contre la
rétrodiffusion et le transfert d'un alias vers l'extérieur avec ses avis (6f, § « État actuel :
retours, rétrodiffusion et transfert »). Le port 25 ne relaie toujours rien. Le module est installé et démarré par
l'hôte `apps/lyxal-groupware`, qui le porte par son `MailModule`, héberge ses dépendances
(`lyxal_auth`, `lyxal_secrets`, `lyxal_storage`) et `lyxal_scheduler` (maintenance), et lui
rattache ses écoutes (workers `lyxal_mail:mail.listener.<id>`), servies pour `smtp` par
`SmtpInboundHandler`, et la relecture de la liste de blocage (`lyxal_mail:mail.block_refresh`). Inscrit au Noyau Technique dans `.agents/AGENTS.md` §6 et dans
[`docs/14-roadmap/ROADMAP_NOYAU.md`](../../docs/14-roadmap/ROADMAP_NOYAU.md). Évolutions à
venir : [`ROADMAP.md`](ROADMAP.md).

Version `0.1.0` (régime pré-production, `.agents/AGENTS.md` §0).

## État actuel : modèle de données (SurrealQL)

Dépendances du manifeste : `lyxal_core`, `lyxal_error`, `lyxal_event`, `lyxal_auth`,
`lyxal_storage`. Licence des fichiers SurrealQL : `AGPL-3.0-only` (en-tête SPDX).

### Tables (`schema/`)

Toutes `TYPE NORMAL SCHEMAFULL`, rattachées à une organisation (`tenant`, `REFERENCE ON DELETE
CASCADE`) : une organisation supprimée emporte tout son courrier. Seule la liste de blocage
(`mail_network_block`) est à l'échelle de l'installation.

| Table | Contenu |
| :--- | :--- |
| `mail_settings` | Réglages de l'installation et des organisations : taille d'un message (50 Mio par défaut), quota par défaut (aucun), conservation des effacements (30 jours, 7 à 365), dossiers par compte (1 000), adresses par compte (100), mots-clés par message (50), mots-clés en usage par dossier (1 000, de 50 à 10 000 ; celui d'une organisation plafonné par celui de l'installation) ; installation seulement : `postmaster`, adresse inscrite qui reçoit le destinataire `postmaster` écrit sans domaine (RFC 5321 §4.5.1, S17) ; limites d'envoi (lot 6) et des filtres Sieve (lot 10) |
| `mail_domain` | Domaine de courrier repris d'un domaine **vérifié** de `lyxal_auth` (M9), forme ASCII seulement (M10), état, séparateur de sous-adresse (`+` ou aucun), nombre d'adresses ; `catch_all` (compte attrape-tout, **aucun par défaut**, S17) et `postmaster` (compte qui reçoit `postmaster@<domaine>` sans adresse inscrite), comptes actifs de la même organisation, effacés quand le compte part en suppression ; le retrait du domaine dans `lyxal_auth` est refusé tant qu'il sert au courrier (`MAIL_DOMAIN_EXISTS`), sauf avec l'organisation |
| `mail_account` | Compte d'un membre (une identité par organisation), état (`active`, `disabled`, `deleting`), adresse principale, quota, compteurs du compte : messages, volume, **numéro de modification du compte** (M6), prochaine UIDVALIDITY, plancher des changements, dossiers, adresses ; index plein texte (lot 9) : clé de recherche scellée (`search_key`) |
| `mail_address` | Adresse d'un compte, alias vers 1 à 50 comptes de l'organisation, ou adresse piège (`trap`, sans compte ni cible, § anti-spam) ; partie locale ASCII en minuscules, préfixe `rp=` réservé (`MAIL_ADDRESS_RESERVED`) ; alias : `senders` (comptes qui peuvent écrire sous l'alias, aucun par défaut), `forward_to` (0 à 10 adresses extérieures, transférées à la réception) |
| `mail_mailbox` | Dossier : titulaire recopié du compte (`owner`, règle de lecture allégée), chemin (`/`), parent, rôle SPECIAL-USE, ordre, UIDVALIDITY, prochain UID, compteurs (total, non lus, `\Deleted` : `deleted_count`, volume, `HIGHESTMODSEQ`), mots-clés en usage (`keywords`, triés, jamais réduits tant que le dossier a des messages, oubliés quand il se vide ; `FLAGS` et `PERMANENTFLAGS` d'IMAP), tenus par les gardes |
| `mail_subscription` | Abonnement IMAP d'un compte (lot 8, décision I10) : `mail_subscription:⟨<clé du compte>_<empreinte BLAKE3 du chemin>⟩`, chemin (existant ou non : `\NonExistent`), titulaire recopié ; survit à la suppression du dossier, suit son renommage ; un dossier créé est abonné ; 2 000 par compte pour un abonnement demandé (`MAIL_SUBSCRIPTION_LIMIT`) ; jamais modifié (un renommage en inscrit un autre) |
| `mail_content` | Contenu d'un message (fichier `.eml` de `lyxal_storage`) : clé `<compte>/<UUID v7>.eml`, fiche de stockage, état `pending` → `stored` → `released`, taille, `protection` (`platform` ; `openpgp`, `client` réservés, M15), lecteurs (`refs`) |
| `mail_message` | Message d'un dossier (un seul, M5), d'identifiant ordonné `mail_message:⟨<clé du dossier>_<10^10 + UID>⟩` (décision P1) : UID, identifiant JMAP (`email_id`, gardé par un déplacement, unique dans le compte), numéros de modification (dont `visible_modseq`, sous-lot 12a), fil immuable (M7), dates (et décalage horaire de `Date` en minutes, `sent_offset`, sous-lot 9d), drapeaux système en booléens, mots-clés en minuscules triés, `Message-ID`, sujet de base et marque de réponse ou de transfert (`subject_reply`), clés de tri (`sort_from`, `sort_to`, `sort_cc`, `sort_display_from`, `sort_display_to`, 64 caractères, sous-lot 9d), enveloppe typée et structure MIME facultatives (M8) ; `origin` (immuable : `delivery`, `append`, `copy`, `move`, `import`) et, pour un message reçu seulement, `reception` : résultats `spf`, `dkim`, `dmarc`, `iprev` (mots de la RFC 8601), `antivirus`, `spam` (objet `{ verdict, score, percent }`, sous-lot 11b), `tls`, sans domaine ni adresse |
| `mail_delivery` | Idempotence d'une remise SMTP (S8) : `mail_delivery:⟨<clé du compte>_<empreinte>⟩`, messages inscrits (un par dossier, aucun pour un message écarté ou refusé), raison du refus d'un filtre Sieve (`rejected`), fin de conservation (7 jours) ; lue et écrite par la session système et le compte de service seulement ; purgée par la maintenance |
| `mail_network_block` | Liste de blocage de l'installation (S18) : réseau (plage CIDR, unique), motif (`manual`, `errors`, `harvest`, `smuggling`), récidives (`strikes`), fin (`expires_at` ; absente : entrée manuelle sans fin), auteur d'une entrée manuelle |
| `mail_tombstone` | Effacements (message effacé ou déplacé hors d'un dossier, dossier supprimé) avec leur numéro de modification, l'`email_id` et le fil du message, pour `QRESYNC` et `Email/changes` |
| `mail_thread` | Fils d'un compte vus par JMAP (sous-lot 12a) : voir « État actuel : synchronisation JMAP » |
| `mail_upload` | Fichiers téléversés par JMAP et pas encore utilisés (sous-lot 12e) : voir « État actuel : JMAP en écriture » |
| `mail_identity` | Identités d'envoi d'un compte (adresse fixe, nom, `reply_to`, `bcc`, deux signatures), automatiques ou créées par la personne (sous-lot 12f) : voir « État actuel : identités et envoi JMAP » |
| `mail_object_state` | Une fiche par compte : numéros d'état `identity`, `submission`, `vacation` et `sieve` (sous-lots 12f et 12g), à part de celui du compte pour que l'issue d'un envoi ne gêne ni les remises ni IMAP |
| `mail_push_subscription`, `mail_push_account` | Abonnements d'appareils aux notifications application fermée (sous-lot 12i), adresse et clés scellées ; créations récentes d'un compte |
| `mail_vacation` | Réponse d'absence d'un compte (sous-lot 12g), une fiche au plus : voir « État actuel : absence et scripts par JMAP » |
| `mail_upload_account` | Une fiche par compte, écrite à chaque réservation d'un téléversement : deux réservations simultanées ne comptent jamais la même place |
| `mail_submission`, `mail_queue_recipient`, `mail_queue_destination`, `mail_dkim_key`, `mail_send_counter` | Envoi (lot 6) : voir « État actuel : envoi » |
| `mail_domain_dns` | Publication DNS d'un domaine par `lyxal_infra` : voir « État actuel : publication DNS » |
| `mail_search_doc` | Index plein texte (lot 9) : voir « État actuel : index plein texte » |
| `mail_sieve_script`, `mail_sieve_seen` | Filtres Sieve (lot 10) : voir « État actuel : filtres Sieve » |
| `mail_report`, `mail_report_row` | Rapports DMARC et TLS reçus (sous-lot 7a) : voir « État actuel : rapports reçus » |
| `mail_sts_policy`, `mail_report_tally`, `mail_report_batch` | MTA-STS et comptes des rapports TLS à émettre (sous-lot 7b) : voir « État actuel : MTA-STS et collecte TLS » |
| `mail_report_job` | Travaux d'envoi des rapports DMARC et TLS émis (sous-lot 7c) : voir « État actuel : rapports émis » |
| `mail_spam_model`, `mail_spam_sample`, `mail_spam_reputation`, `mail_spam_sender`, `mail_quarantine` | Anti-spam (sous-lot 11b) : voir « État actuel : anti-spam, socle SurrealQL » |

### Droits (`fn::mail_can`, seed `seeds/mail_auth.surql`)

| Permission | Portée | Mot de passe d'application | Rôles | Donne |
| :--- | :--- | :-: | :--- | :--- |
| `mail.mailbox.access` | organisation | oui | membre, administrateur | sa propre boîte (identité du compte = identité de la session) |
| `mail.domain.manage` | organisation | non | administrateur | domaines, comptes, adresses, alias, réglages ; **jamais** le contenu des boîtes (M11) |
| `mail.installation.manage` | installation | non | administrateur de la plateforme | réglages de l'installation (dont `postmaster`), entrées manuelles de la liste de blocage, sa lecture et ses retraits |
| `mail.worker` | installation | non | aucun (compte de service) | résolution des destinataires, remise et dépôt dans tout compte, bannissements automatiques et lecture des réseaux bloqués, maintenance ; file d'envoi, clés DKIM, avis reçus |
| `mail.send` | organisation | oui | membre, administrateur | envoyer sous ses propres adresses (§8.3 du plan du lot 6), lire et annuler ses envois |
| `mail.relay` | installation | non | aucun (compte de service d'un module) | déposer par le contrat public sous les expéditeurs des modules d'un domaine, lire et annuler ces envois |
| `mail.report.read` | organisation | non | administrateur | lire les rapports DMARC et TLS reçus des domaines de l'organisation (sous-lot 7a, décision W15) ; attribuable seul, sans `mail.domain.manage` |

Une fiche invisible est « introuvable ». Les fonctions qui touchent aux fichiers (lien d'un
contenu, maintenance) passent par les fonctions publiques de `lyxal_storage` : elles s'exécutent
sous la session système de l'hôte (ou un compte de service qui a aussi `storage.worker`).

**Règle de lecture par fiche (décision P1).** `mail_message`,
`mail_tombstone`, `mail_mailbox` et `mail_subscription` (lot 8b) portent l'organisation et le titulaire du compte (`tenant`, `owner`, recopiés et
gardés ; le titulaire d'un compte ne change jamais : l'identité ne se remplace pas, et une
identité supprimée met le compte en suppression). Leur permission `select`, même texte sur les
quatre tables, compare ces champs à la session lue par chemins : session active et non expirée,
sujet actif, session postérieure à son `not_before`, version des droits du jeton à jour (un
membre retiré de l'organisation, un rôle ou une permission retirés : refus dès l'écriture qui
l'incrémente), puis titulaire dans son organisation active avec `mail.mailbox.access`, ou compte
de service (`mail.worker`). Même portée que `fn::mail_can` pour une boîte, sans appel de fonction
(13 µs par fiche au lieu de 360 µs) ; l'administrateur ne lit jamais une fiche d'une boîte (M11).
Les fonctions publiques contrôlent en plus `fn::mail_can` une fois par appel (dossier, compte ou
message visé).

**Règles de session reprises de `lyxal_auth` (décision P6).** Pour son coût, cette règle recopie
les règles de validité d'une session de `lyxal_auth` au lieu d'appeler `fn::auth_session_valid` :
état de la session et expirations (absolue et d'inactivité), sujet actif (identité ou
application), session postérieure au `not_before` du sujet, version des droits du jeton (`pv`) à
jour, permission portée par le jeton. Écart accepté, consigné aussi dans le README de
`lyxal_auth` : toute évolution de ces règles dans `lyxal_auth` met à jour cette règle dans le
même changement. Une session issue d'une clé d'API ou d'un mot de passe d'application est
révoquée avec lui et n'expire jamais après lui (décision P5) : la règle n'a pas à relire le moyen
(banc `plages` : le même jeton ne lit plus rien après la révocation). Les écritures gardent le contrôle complet. `mail_message.protection` est recopiée
du contenu : une page ne lit pas le contenu.

### Gardes et compteurs (`events/mail_guards.surql`, `functions/mail_guard.surql`)

Un événement par table appelle `fn::mail_write_refusal` (refus : `THROW` d'un code `MAIL_*`)
puis `fn::mail_counters_apply`, dans la transaction de **chaque** écriture, quelle qu'en soit
l'origine (fonction, écriture directe, cascade) : compteurs des dossiers et du compte, pierres
tombales, lecteurs des contenus, six dossiers créés avec le compte, adresses retirées d'un compte
en suppression. Les champs de compteurs ne s'écrivent pas directement (permission du compte de
service) ; une écriture de message ou de dossier qui ne fait pas avancer le numéro de modification
est refusée ; UID strictement croissants, jamais réutilisés ; identité, compte, contenu et fil
immuables. Les messages d'un compte désactivé ne changent ni ne s'effacent plus (ceux d'un compte
en suppression ne changent plus, la purge les efface), sauf par l'exploitation (session système,
compte de service). Réception : un message d'origine `delivery` n'est inscrit que par le service
de remise (session système, compte de service) et porte ses sept résultats de réception ; aucune
autre origine ne les porte ; l'attrape-tout et le postmaster d'un domaine ne se posent que sur un
compte actif de son organisation. Le domaine de `lyxal_auth` est lu par son contrat public
(`fn::auth_organization_domain_get`), l'adhésion du titulaire d'un nouveau compte aussi
(`fn::auth_organization_member_check`, décision P4), jamais dans leurs tables.

### Fonctions publiques (`functions/`)

| Domaine | Fonctions |
| :--- | :--- |
| Réglages, domaines | `mail_settings_get`, `mail_settings_set` (dont `postmaster` et `arc_trusted_sealers`, installation seulement), `mail_domain_create`, `_get`, `_list`, `_update` (dont `catch_all`, `postmaster`, `clear`), `_delete` |
| Comptes, adresses | `mail_account_create` (compte, adresse principale, six dossiers), `_get`, `_list`, `_update`, `_delete` ; `mail_quota_get` ; `mail_person_addresses` (adresses qui désignent une personne, sans droit d'envoi), `mail_address_people` (personnes à qui mènent des adresses), session système ; `mail_address_create`, `_update`, `_delete`, `_list` |
| Réception (session système, `mail.worker`) | `mail_recipient_resolve` (remplace `mail_address_resolve` : domaine actif sinon `MAIL_RELAY_DENIED` ; adresse exacte, sans sous-adresse, `postmaster`, attrape-tout ; comptes actifs, `quota_full` et script Sieve actif par compte ; taille maximale de l'organisation) ; `mail_delivery_begin` (compte, taille, quota, idempotence : contenu réservé, ou `duplicate` et ses messages) ; `mail_delivery_commit` (1 à 32 messages d'un compte en une transaction, chacun vers 0 à 8 dossiers ; une erreur d'élément n'annule pas les autres ; 33 : `MAIL_DELIVERY_BATCH_TOO_LARGE`) ; `mail_delivery_purge` |
| Filtres Sieve | `mail_sieve_script_list`, `_get`, `_put`, `_space`, `_activate`, `_rename`, `_delete`, `mail_sieve_prepare`, `mail_sieve_seen_claim`, `mail_sieve_script_broken`, `mail_sieve_redirect_list` (§ « État actuel : filtres Sieve ») |
| Liste de blocage | `mail_block_create` (entrée manuelle : `mail.installation.manage` ; bannissement automatique : `mail.worker`, 1 h doublée à chaque récidive, 24 h au plus), `_list` (curseur : réseau), `_delete`, `_active` (réseaux en vigueur, lus par chaque nœud) |
| Dossiers | `mail_mailbox_create` (par nom et parent, ou par chemin complet : parents manquants créés dans la transaction, 16 niveaux, rôle sur le dernier ; `CREATE` d'IMAP), `_get`, `_list` (`deleted_count`, `keywords`, `keywords_full`), `_update` (renommage, déplacement, par chemin complet avec parents créés ; sous-dossiers réécrits et abonnements déplacés ; `INBOX` jamais renommée), `_delete` (abonnement gardé) |
| Abonnements | `mail_subscription_list` (`{ items: [{ path, exists }], next }`, page par chemin : `after`, `limit` de 1 000, 2 000 au plus ; les abonnements des dossiers créés dépassent la limite des abonnements demandés, rien n'est tronqué), `mail_subscription_set` (idempotente, nom existant ou non) |
| Messages | `mail_message_create`, `_get`, `_list` (curseur de date, plage d'UID ou liste d'UID épars ; projections `uid` (50 000 par page), `flags` (5 000), `summary`, `full`), `_keys` (lecture propre des clés, sous-lot 9f : projections `size` (UID et taille, photographie de POP3, 50 000 par appel), `sort` et `thread` (clés de `SORT` et de `THREAD`, 5 000 par appel) ; plage d'UID avec `limit`, ou liste de 5 000 UID ; une lecture bornée par appel ; session système de l'hôte seulement, après le contrôle du titulaire par `mail_mailbox_scope` ; § « Lot 9 : décisions du CTO et bilan »), `_changes` (depuis un numéro de modification, effacements compris), `_flags_set` (`CONDSTORE` ; état après l'appel rendu), `_move` (nouvelle fiche dans le dossier cible, ancienne retirée, même `email_id` ; un message déjà dans le dossier cible reste inchangé), `_copy` (`_move` et `_copy` : `uid_validity` de la cible pour `COPYUID`), `_expunge` (messages nommés, UID `\Deleted`, ou tous les messages du dossier par lots de 500) ; messages désignés par identifiants (`messages`) ou par UID d'un dossier (`mailbox` et `uids`, décision I32, UID absents ignorés) ; `mail_thread_get` |
| JMAP | `mail_account_scope`, `mail_jmap_mailboxes`, `mail_email_get`, `mail_thread_get`, `mail_jmap_states`, `mail_change_states`, `mail_email_changes`, `mail_thread_changes`, `mail_mailbox_changes`, `mail_email_query`, `mail_email_query_changes`, `mail_search_account_resolve` ; écriture, session système : `mail_email_create`, `_update`, `_destroy`, `mail_jmap_mailbox_create`, `_update`, `_destroy`, `mail_upload_begin`, `_commit`, `_release`, `_open`, `_purge` ; envoi, session système : `mail_identity_list`, `_changes`, `_create`, `_update`, `_delete`, `mail_jmap_submission_list`, `_recipients`, `_changes`, `_query`, `_delete` ; absence et filtres : `mail_vacation_get`, `_set`, `_prepare`, `mail_jmap_sieve_list`, `_create`, `_update`, `_delete`, `_activate` (§ « État actuel : synchronisation JMAP », « JMAP en lecture », « recherche JMAP », « JMAP en écriture », « identités et envoi JMAP », « absence et scripts par JMAP ») |
| Recherche | `mail_message_search` : critères de `SEARCH` sur les métadonnées (drapeaux, mots-clés, tailles, dates, `MODSEQ`, `EMAILID`, `THREADID`, enveloppe) et feuille `text` de l'index plein texte (lot 9, § « État actuel : index plein texte »), programme en notation postfixe évalué par une pile (SurrealDB 3.3.4 refuse une fonction récursive au-delà d'une dizaine de niveaux), une fenêtre de 1 000 à 50 000 messages par appel (`next_uid`), aucun fichier lu ; `{ uids, scanned, next_uid, unindexed }` ; `MAIL_SEARCH_LIMIT` au-delà de 5 000 000 évaluations par appel |
| Anti-spam | `mail_spam_feedback`, `mail_spam_sender_list`, `_sender_add`, `_sender_remove`, `mail_spam_model_status`, `_model_reset` ; compte de service : `mail_spam_prepare`, `_key_set`, `_sample_claim`, `_sample_record`, `_model_claim`, `_model_commit`, `_model_open`, `_sample_page`, `_retrain_due`, `_training_backlog`, `_sent_record` ; quarantaine : `mail_quarantine_list`, `_release`, `_delete` (titulaire), `_summary` (administrateur) (§ « État actuel : anti-spam, socle SurrealQL ») |
| Index plein texte | `mail_search_key_get`, `_key_set`, `_index_write`, `_pending`, `_failed`, `_reindex`, `_status` (§ « État actuel : index plein texte ») |
| Notifications application fermée (session système) | `mail_push_subscription_list`, `_create`, `_update`, `_delete` ; worker : `mail_push_sweep`, `_claim`, `_record`, `_revoke`, `_purge` |
| Contenus, maintenance | `mail_content_begin`, `_attach`, `_open`, `_expire` ; `mail_tombstone_purge` ; `mail_account_purge_step` |

Toutes : `$params: object`, entrées par le moteur de `lyxal_core` (`fn::validation_fields_execute`
pour les fonctions appelées à chaque commande IMAP : listes, drapeaux, copies, déplacements,
effacements, abonnements, recherche), `fn::result_ok` /
`fn::error_result`, écriture principale vérifiée (`MAIL_WRITE_FORBIDDEN`), listes par curseur.
**Lectures bornées (décision P1).** Dans une fonction, SurrealDB 3.3.4 évalue la permission de la
table sur chaque ligne parcourue : une page ne doit parcourir que ce qu'elle rend. Pages par UID :
plages d'identifiants bornées. Pages par date : deux clés calculées du message, `mailbox_order`
(dossier, date, UID) et `account_order` (compte, date, `email_id` ; absente sous `\Deleted`),
croissantes du plus récent au plus ancien, chacune sous un index d'un seul champ. `LIMIT` arrête
ce parcours, et les fiches arrivent dans l'ordre de l'index, à trois conditions vérifiées sur
3.3.4 : `WITH INDEX`, deux bornes sur la clé, pas d'`ORDER BY` (`functions/mail_access.surql`).
Chaque lecture contrôle aussi le compte et le dossier de la fiche. Un UID effacé ne coûte rien.
Les changements depuis un numéro de modification ne parcourent que les fiches changées (index
`(compte, modseq)`). Clés texte de largeur fixe, car le moteur de validation de `lyxal_core` ne
lit pas un identifiant tableau (`mail_message:[dossier, uid]`).
Fonctions internes (`COMMENT` « Interne ») : `fn::mail_can`, `fn::mail_settings_effective`,
`fn::mail_session_account`, `fn::mail_address_normalize`, `fn::mail_modseq_next`,
`fn::mail_thread_assign`, `fn::mail_content_release`, `fn::mail_content_bucket` (bucket
`lyxal-mail` de l'organisation, cherché sur toutes les pages), `fn::mail_content_remove`,
`fn::mail_write_refusal`, `fn::mail_counters_apply`, `fn::mail_keywords_merge`,
`fn::mail_keyword_pattern`, `fn::mail_keywords_rule`, `fn::mail_keywords_check`,
`fn::mail_keywords_room`, `fn::mail_message_target_fields`, `fn::mail_message_targets`,
`fn::mail_message_uids_resolve`, `fn::mail_flags_apply`, `fn::mail_messages_load`,
`fn::mail_message_key`, `fn::mail_message_key_text`, `fn::mail_message_date_key_text`, `fn::mail_account_date_key_text`,
`fn::mail_message_rows`, `fn::mail_message_uid_page`, `fn::mail_page_span`, `fn::mail_message_date_page`,
`fn::mail_mailbox_path_parse`, `fn::mail_mailbox_ensure`, `fn::mail_subscription_key`,
`fn::mail_search_check`, `fn::mail_search_leaf_valid`, `fn::mail_search_match`, `fn::mail_recipient_accounts`,
`fn::mail_delivery_item` (un élément d'un lot : tous les contrôles avant les écritures),
`fn::mail_delivery_key`, `fn::mail_delivery_item_check` (contrôle d'un élément d'un lot).

**Contrôle allégé des paramètres de remise (décisions S12, P4).** `fn::mail_delivery_commit`,
appelée par le seul service de remise, fait valider par `lyxal_core` les champs scalaires de
chaque élément, la forme des listes d'identifiants, les résultats de réception et la taille
sérialisée de l'enveloppe (256 Kio) et de la structure (1 Mio) : primitives du Core appelées
directement pour chaque élément (`fn::mail_delivery_item_check`) et rapport par
`fn::validation_checks_report`, sans fermeture par contrôle, pour que le coût d'un élément ne
monte ni avec la taille du lot ni avec celle de l'enveloppe ; la forme détaillée de l'enveloppe
est garantie par le schéma de `mail_message`. Une valeur hors schéma fait refuser l'écriture par
la base (erreur de la base, pas un code `MAIL_*` : SurrealQL ne rattrape pas une erreur) et annule
le lot ; le service de remise reprend alors le lot élément par élément, et l'élément en cause
échoue seul. `fn::mail_message_create` (dépôt par un titulaire) garde la validation complète.

### Erreurs et événements

111 codes `MAIL_*` en master data (`error/<thème>/`, traduits en français et en anglais ;
`MAIL_CONTENT_UNAVAILABLE`, `MAIL_SCANNER_UNAVAILABLE`, `MAIL_QUEUE_CLAIM_LOST`, `MAIL_SEARCH_INDEX_BUSY`,
`MAIL_PUSH_RATE_LIMITED`, `MAIL_SEND_LIMIT_EXCEEDED`, `MAIL_SIEVE_VERSION_CONFLICT` et `MAIL_SPAM_LEASE_LOST` à réessayer), dont 10 pour l'anti-spam (thème `antispam`, § « État actuel : anti-spam, socle SurrealQL »), 10 pour les filtres
Sieve (thème `sieve`, § « État actuel : filtres Sieve »), 11 pour l'envoi (« État actuel : envoi »), 1 pour la publication DNS (`MAIL_DNS_REFUSED`, thème `dns`), 4 pour les rapports reçus et 2 pour MTA-STS (thème
`rapports`, § « État actuel : rapports reçus » et « État actuel : MTA-STS et collecte TLS ») et 8
pour la réception :
`MAIL_RELAY_DENIED`, `MAIL_RECIPIENT_DISABLED` (thème `adresses`), `MAIL_DELIVERY_REJECTED`,
`MAIL_MESSAGE_INFECTED`, `MAIL_SCANNER_UNAVAILABLE`, `MAIL_DELIVERY_BATCH_TOO_LARGE` (`reception`),
`MAIL_BLOCK_EXISTS`, `MAIL_BLOCK_NOT_FOUND` (`blocage`) ; ils ne sont jamais rendus à un serveur
expéditeur (la session SMTP les traduit). IMAP (lot 8) : `MAIL_SUBSCRIPTION_LIMIT` (`dossiers`),
`MAIL_SEARCH_LIMIT` (`messages`) ; `MAIL_KEYWORD_LIMIT` couvre aussi les mots-clés en usage d'un
dossier (`max_keywords_per_mailbox`). Index plein texte (lot 9) : `MAIL_SEARCH_KEY_NOT_FOUND`,
`MAIL_SEARCH_KEY_EXISTS` (`comptes`), `MAIL_SEARCH_INDEX_BUSY`, `MAIL_SEARCH_VERSION_STALE`
(`messages`). Lire, ranger ou marquer un message ne publie aucun
événement (décision I29). Événements publiés par `fn::event_publish`, sans donnée
personnelle (identifiants et compteurs seulement) : `mail.domain.created`, `mail.domain.deleted`,
`mail.account.created`, `mail.account.deleted` (fin de la purge), `mail.address.created`,
`mail.address.deleted`, `mail.quota.exceeded` (premier refus depuis le dernier passage sous le
quota ou le dernier changement de quota), et `mail.message.received` (décision S15) : un par
compte destinataire, dans la transaction de l'inscription d'un message d'origine `delivery`
(jamais pour une copie, un déplacement ou un dépôt du titulaire) ; charge utile : `tenant`,
`account`, `mailbox`, `message`, `email_id`, `size`, `received_at`, `has_attachment`,
`protection`, `reception`, `spam` (verdict seul, sous-lot 11b) ; ni adresse, ni domaine, ni sujet, ni `Message-ID` ;
`mail.report.received` à la clôture d'un rapport reçu (sous-lot 7a) ; `mail.spam.model_trained`
et `mail.spam.model_reset` (sous-lot 11b), `mail.spam.quarantined` (sous-lot 11f).

### Banc SurrealQL

`tests/*.test.surql` (`scripts/ci/test_lyxal_modules.py`) : `reglages`, `domaines`, `comptes`,
`adresses`, `dossiers`, `messages`, `synchronisation`, `contenus`, `droits`, `plages`,
`organisations`, `reception` (résolution : relais refusé, inconnu, désactivé, sous-adresse,
alias, attrape-tout, `postmaster` avec et sans domaine, quota plein, taille de l'organisation ;
remise : ouverture, doublon, lot de 32, élément en erreur sans annuler les autres, lot de 33
refusé, origine, résultats de réception, compteurs égaux au contenu, dossier « Junk » ; événement
publié une fois par compte, sans adresse ni sujet), `blocages` (CIDR valide et invalide, doublon,
expiration, récidive, droits des entrées manuelles et des bannissements), `imap` (lot 8 :
abonnements, création et renommage par chemin, `keywords` et `deleted_count` égaux au contenu
réel, limite des mots-clés d'un dossier, projections `uid` et `flags`, écritures par UID,
effacement en mode `all` sur 1 536 messages, recherche par chaque critère, droits, écritures
filtrées), `recherche` (lot 9a : index plein texte, § « État actuel : index plein texte »),
`tri` (sous-lots 9d et 9f : clés rangées, projections `sort` et `thread` de
`fn::mail_message_keys`), `pop3` (sous-lots 9e et 9f : projection `size` de
`fn::mail_message_keys`, pages, bornes, droits ;
`\Seen` de `RETR` ; effacements de `QUIT` par UID, message effacé ailleurs ignoré, message non
marqué jamais effacé), `filtres` (lot 10b : scripts Sieve, remise vers plusieurs dossiers,
redirection et réponse d'absence, § « État actuel : filtres Sieve »), `rapports` (sous-lot 7a,
§ « État actuel : rapports reçus »), `sts` et `comptes_rapports` (sous-lots 7b et 7c, § « État actuel :
MTA-STS et collecte TLS » et « État actuel : rapports émis »), `antispam` (sous-lot 11b, § « État actuel :
anti-spam, socle SurrealQL ») —
chaque fonction appelée ; sessions système, compte de service, administrateur, titulaire, autre
membre, autre organisation ; écritures filtrées (`MAIL_WRITE_FORBIDDEN`) ; écritures directes
refusées par les gardes ; compteurs égaux au contenu réel ; suppression d'une organisation ;
`plages` : identifiants ordonnés, pages par UID à travers des UID effacés, pages par date à
travers des dates éloignées et des égalités, aucune fiche d'un autre compte lue par une plage
d'identifiants (autre membre, autre organisation, administrateur), clés de date jamais choisies
par l'appelant, identifiant et UID gardés.

## État actuel : rapports reçus (sous-lot 7a du lot 7)

Les grands fournisseurs envoient chaque jour à nos domaines deux sortes de rapports : DMARC
agrégés (RFC 7489, XML : qui envoie sous notre domaine et avec quel résultat SPF, DKIM, DMARC) et
TLS SMTP (RFC 8460, JSON : nos MX ont-ils été joints en TLS). Ils sont lus, rangés en données et
consultables par l'administrateur, **jamais déposés en boîte** (décision W8). Rien n'est jamais
déduit d'un rapport (aucune action automatique) ; ils préparent le durcissement de DMARC
(`p=quarantine`, lot 13). Décisions du CTO W1 à W16 et décisions d'exécution : § « Lot 7 :
décisions du CTO et bilan ».

**Adresses de rapport.** Chaque domaine porte deux parties locales réservées,
`dmarc_report_local` (`dmarc-reports` par défaut) et `tls_report_local` (`tls-reports`), choisies
à la création ou changées par `fn::mail_domain_update` ; une partie locale déjà portée par une
adresse, un alias ou un expéditeur des modules du domaine, ou les deux identiques, est refusée
(`MAIL_REPORT_ADDRESS_CONFLICT`), comme une adresse ou un alias créés ensuite sur une partie
réservée ; le préfixe `rp=` reste refusé (`MAIL_ADDRESS_RESERVED`). `fn::mail_recipient_resolve`
rend `kind: report` (`report_kind` `dmarc` ou `tls`, identifiant du domaine) ; la session du port
25 et la route locale les acceptent comme une adresse de boîte.

**Publication.** La déclaration à `lyxal_infra` (`fn::mail__dns_records`, interne, appelée par
`mail.dkim_provision`) écrit le DMARC de l'hôte suivi de `; rua=mailto:<dmarc_report_local>@<domaine>`
et un TXT `_smtp._tls.<domaine>` exclusif `v=TLSRPTv1; rua=mailto:<tls_report_local>@<domaine>`
(`fn::mail__dns_report_records`). Les adresses sont sur le domaine lui-même : aucune autorisation
de destination extérieure à publier. La valeur `[dns.publish] dmarc` de l'hôte ne porte ni `rua=`
ni `ruf=` (refus au démarrage de `lyxal-groupware`).

**Traitement** (`lyxal_mail::report::ReportIngest`, branché sur `DeliveryPipeline::with_reports`,
appelé par `Reception` après l'antivirus commun) :

1. lecture par `lyxal_mail_proto::report` (XML DMARC, JSON TLS, en clair, gzip ou ZIP, quatre
   parties essayées au plus) hors de la boucle asynchrone (`spawn_blocking`), dans les bornes de
   `ReportLimits` (section `[reports]` de l'hôte) ;
2. domaine de la politique (DMARC : `policy_published.domain` ; TLS : chaque `policy-domain`)
   égal au domaine de l'adresse ou à un de ses sous-domaines, sinon écarté (`foreign_domain`) ;
3. mise en forme : 5 résultats DKIM, 1 SPF, 32 MX par ligne au plus, noms coupés à 255
   caractères, contact de plus de 254 caractères retiré, `pct` au-delà de 100 retiré ;
4. inscription : `fn::mail_report_open` (clé d'idempotence BLAKE3 du domaine, de la sorte, de
   l'émetteur et de l'identifiant du rapport), lignes par lots de 500 (`fn::mail_report_rows`,
   identifiants déterministes par rang, `INSERT IGNORE` : une lecture interrompue reprend sans
   doublon), `fn::mail_report_close` (toutes les lignes annoncées écrites ; totaux recalculés
   depuis les lignes ; événement `mail.report.received`) ;
5. `authenticated` : verdict DMARC `pass` du message porteur (visible à la consultation).

Réponse SMTP : `250` après l'inscription ; rapport illisible, hors bornes, étranger, en double ou
au-delà de la limite quotidienne du domaine (`reports_per_domain_per_day`, 500 par défaut) :
`250` aussi (le rejeter le ferait renvoyer), compté ; seule une panne de la base rend
`451 4.3.0` (nouvel essai sans doublon). Un message adressé à la fois à une adresse de rapport et
à une boîte est remis à la boîte et lu comme rapport.

**Fonctions** (`functions/mail_report.surql`) :

| Fonction | Droit | Rôle |
| :--- | :--- | :--- |
| `mail_report_open` | session système, `mail.worker` | ouvre un rapport (`state` : `open`, `duplicate` ou `limited`) ; période d'une heure à sept jours, sinon `MAIL_REPORT_INVALID` |
| `mail_report_rows` | idem | 1 à 500 lignes contrôlées par `lyxal_core` (`fn::mail_report_row_check` : primitives appelées directement et `fn::validation_checks_report`, éléments d'un lot du worker), écrites en un seul `INSERT IGNORE`, à partir d'un `offset` ; première ligne refusée rendue avec son rang et ses champs en erreur ; rapport absent ou clos : `MAIL_REPORT_NOT_FOUND` |
| `mail_report_close` | idem | clôt, somme `messages` et `failures` depuis les lignes, publie l'événement |
| `mail_report_list` | `mail.report.read` | rapports clos d'un domaine par sorte et période (400 jours au plus, sinon `MAIL_REPORT_RANGE_INVALID`), page par curseur |
| `mail_report_get` | `mail.report.read` | un rapport clos et ses lignes par rang (500 par page, 2 000 au plus) |
| `mail_report_summary` | `mail.report.read` | par jour UTC sur 90 jours au plus : messages, DMARC réussis et en échec, sessions TLS réussies et en échec ; 20 sources en échec DMARC au plus |
| `mail_report_purge` | session système, `mail.worker` | rapports clos au-delà de `report_retention_days` (installation, 180 jours, 30 à 400) et rapports restés ouverts plus d'une heure, avec leurs lignes ; étape 6 de `mail.maintenance` |

Fonctions internes : `fn::mail_report_key`, `fn::mail_report_limits`, `fn::mail_report_refusal`,
`fn::mail_report_row_check` (avec `fn::mail_report_auth_check`, résultats DKIM et SPF d'une ligne
DMARC, et `fn::mail_report_detail_check`, détails d'échec d'une ligne TLS),
`fn::mail__dns_report_records`. Un rapport ouvert est introuvable à
la consultation. Les lignes DMARC portent des adresses IP de serveurs d'envoi : visibles du seul
droit `mail.report.read` (la lecture de `mail_domain` l'admet aussi), jamais dans un événement ni
au journal.

**Données.** `mail_report` (organisation, domaine, sorte, clé d'idempotence unique, émetteur,
période et jour UTC de son début, politique DMARC publiée, `authenticated`, état `open` puis
`closed`, lignes annoncées et écrites, totaux, dates) et `mail_report_row` (rang, `messages`,
`failures` ; DMARC : `source_ip`, `disposition`, `dkim`, `spf`, `header_from`, `envelope_from`,
`auth` ; TLS : `policy_type`, `policy_domain`, `mx_host`, `success`, `failure`, `details` de
1 000 au plus), effacés avec leur domaine. Écriture réservée à la session système et au compte de
service ; gardes de `fn::mail_write_refusal` : rapport créé ouvert seulement, jamais rouvert,
organisation et domaine cohérents, aucune ligne ajoutée à un rapport clos ni au-delà des lignes
annoncées.

**Réglages** (`mail_settings`) : `reports_per_domain_per_day` (organisation, plafonné par
l'installation, 500 par défaut) et `report_retention_days` (installation seulement).

**Événement** `mail.report.received` : `tenant`, `domain` et `report` (identifiants), `kind`,
`messages`, `failures`, `authenticated`, `at` ; ni adresse IP, ni émetteur, ni nom de domaine.

**Erreurs** (thème `rapports`) : `MAIL_REPORT_ADDRESS_CONFLICT`, `MAIL_REPORT_INVALID`,
`MAIL_REPORT_NOT_FOUND`, `MAIL_REPORT_RANGE_INVALID`.

**Mesures** (`/metrics` de `lyxal-groupware`, avec la session SMTP) : `report_recorded_dmarc`,
`report_recorded_tls`, `report_duplicate`, `report_limited`, `report_rows`, `report_failed`,
`report_discarded_<motif>` (`message`, `not_found`, `parse`, `decompress`, `too_large`,
`limits`, `timeout`, `foreign_domain`, `invalid`).

**Essais.** Banc SurrealQL `tests/rapports.test.surql` (adresses et conflits, ouverture, doublon,
reprise, lignes en trop ou manquantes, période, limite quotidienne, consultation et ses droits,
gardes des écritures directes, purge, suppression du domaine) ; essais Rust `tests/it/reports.rs`
(rapport DMARC et TLS rangés, doublon, domaine étranger, message sans rapport, compteurs,
événement sans donnée personnelle, consultation, purge, port 25 avec une adresse de rapport et
une boîte dans la même transaction).

## État actuel : MTA-STS et collecte TLS (sous-lot 7b du lot 7)

MTA-STS (RFC 8461) permet à un domaine d'exiger qu'on lui écrive en TLS vérifié, vers ses seuls
MX ; TLS-RPT (RFC 8460) lui rend compte des échecs. Au 7b, l'envoi applique les politiques des
domaines destinataires et compte le résultat TLS de chaque connexion ; nos domaines publient et
servent leur propre politique. La composition et l'envoi des rapports TLS-RPT sont décrits au
§ « État actuel : rapports émis » (7c).

**Politiques des destinataires (envoi).** Vers les MX (jamais vers le relais sortant ni par la
route locale), quand `[outbound] mta_sts` est vrai (défaut) et que le TLS de l'hôte est présent :

1. TXT `_mta-sts.<domaine>` par le résolveur du nœud (un seul `v=STSv1` valide, sinon aucune
   politique) ;
2. politique gardée valide et même `id` : appliquée sans requête (mémoire du nœud, 5 minutes et
   10 000 domaines au plus, puis cache partagé `mail_sts_policy` de la base) ;
3. sinon `GET https://mta-sts.<domaine>/.well-known/mta-sts.txt` par `lyxal_outbound`
   (`OutboundPolicyFetcher` : destination choisie avec contrôle SSRF complet, TLS `WebPki`,
   aucune redirection suivie, 64 Kio, `200` et `text/plain` exigés, délai
   `sts_fetch_timeout_seconds`, aucune reprise) ; lecture par `lyxal_mail_proto::tls_policy` ;
4. lecture en échec avec une politique encore valide : l'ancienne s'applique ; sans politique :
   envoi opportuniste, échec compté `sts-policy-fetch-error`.

| Mode | MX retenus | TLS | Échec |
| :--- | :--- | :--- | :--- |
| `enforce` | ceux qui correspondent à un motif `mx` ; aucun : `451 4.7.5` « MTA-STS: no MX matches policy » | `STARTTLS` exigé, certificat vérifié (`webpki-roots`) avec le nom du MX (`TargetTls::Verified`) | MX suivant ; aucun : `451 4.7.5` « MTA-STS: no MX with valid TLS » (nouvel essai par la file) ; **jamais de repli en clair** |
| `testing` | tous | TLS vérifié tenté | repli opportuniste puis en clair, échec compté |
| `none`, pas de politique | tous | opportuniste (lot 6) | lot 6 |

`last_result.tls.policy` vaut `sts` ou `none`. Le mode `none` vaut « pas de politique ». La
tâche `mail.sts_refresh` (toutes les heures, `StsRefresher`) relit les politiques qui expirent
dans moins de 24 heures et retire celles expirées depuis plus de 7 jours.

**Collecte TLS.** Chaque connexion neuve vers un MX (pas une connexion reprise du pool) est
remise au registre du nœud (`ReportLedger`) quand `[reports] enabled` de l'hôte est vrai : clé
(jour, domaine, type de politique `sts` ou `no-policy-found`, identifiant, résultat `success` ou
type d'échec de la RFC 8460, et pour un échec le MX, son adresse et la nôtre), lignes de la
politique. Le registre (100 000 clés au plus ; au-delà, connexions perdues et comptées) est
écrit chaque minute par le worker `lyxal_mail:mail.report_ledger`, et à l'arrêt, par lots de
500 (`fn::mail_report_tally_flush`) ; un lot porte un identifiant tiré par `OsRng`, inscrit dans
`mail_report_batch` dans la même transaction que ses comptes : un lot renvoyé après une réponse
perdue n'est jamais compté deux fois. Échecs TLS classés : `starttls-not-supported`,
`certificate-host-mismatch`, `certificate-expired`, `certificate-not-trusted` (classement de
l'erreur de `rustls` par l'hôte), `validation-failure`, `sts-policy-fetch-error`,
`sts-policy-invalid`.

**Politique de nos domaines.** Réglage `mta_sts { mode: none | testing | enforce, max_age
(86 400 à 31 557 600 s) }` du domaine (`fn::mail_domain_create`, `fn::mail_domain_update`),
`{ none, 604 800 }` par défaut, changé par l'administrateur seulement. L'hôte sert la politique
sur son écoute `[mta_sts]` (`fn::mail_sts_policy_serve`, texte canonique de
`fn::mail_sts_policy_text` : `version`, `mode`, un `mx:` par MX publié, `max_age`). Publication
par `lyxal_infra` (tâche `mail.dkim_provision`) si le mode n'est pas `none` **et** qu'un
certificat de l'hôte couvre `mta-sts.<domaine>` : TXT `_mta-sts.<domaine>` `v=STSv1;
id=<20 caractères de l'empreinte BLAKE3 de la politique>` et `CNAME mta-sts.<domaine>` vers
`[mta_sts] host` ; un domaine non couvert est compté (`sts_uncovered`) et met la sonde en
« dégradé ».

| Table | Contenu |
| :--- | :--- |
| `mail_sts_policy` | Cache de l'installation, un par domaine destinataire (`mail_sts_policy:⟨<domaine>⟩`) : `id` du TXT, mode, motifs `mx`, `max_age`, lecture, expiration, dernier échec et nombre d'échecs ; session système et compte de service seulement |
| `mail_report_tally` | Comptes des rapports à émettre, un par sorte, jour, domaine et clé (`mail_report_tally:⟨tls_<jour>_<empreinte BLAKE3>⟩`), politique vue ; purgés 7 jours après leur jour |
| `mail_report_batch` | Lots de comptes déjà ajoutés (identifiant du nœud) ; purgés après 2 jours |

| Fonction | Appelant | Rôle |
| :--- | :--- | :--- |
| `mail_sts_policy_get` | session système, `mail.worker` | politiques gardées de 100 domaines au plus |
| `mail_sts_policy_store` | idem | range une politique lue, ou note un échec de lecture sans perdre la politique |
| `mail_sts_due` | idem | domaines à relire (expiration dans moins de 24 heures), politiques expirées depuis 7 jours retirées |
| `mail_sts_policy_serve` | idem | politique d'un de nos domaines pour `mta-sts.<domaine>` ; inconnu, désactivé ou `none` : `MAIL_STS_NOT_PUBLISHED` |
| `mail_report_tally_flush` | idem | ajoute un lot de 1 à 500 comptes ; lot déjà ajouté : `{ applied: 0, duplicate: true }` |

Fonctions internes : `fn::mail_sts_policy_text`, `fn::mail__dns_sts_covered`,
`fn::mail__dns_sts_records`. Entrées contrôlées par `fn::validation_fields_execute` de
`lyxal_core`. La maintenance (`mail.maintenance`) purge comptes et lots (`report_tallies`).

**Erreurs** (thème `rapports`) : `MAIL_STS_POLICY_INVALID`, `MAIL_STS_NOT_PUBLISHED`.

**Mesures** (`/metrics` de `lyxal-groupware`, avec l'envoi ; ni domaine ni adresse) :
`sts_policies_fetched`, `sts_policies_cached`, `sts_fetch_errors`, `sts_policies_invalid`,
`sts_recipients_held`, `policy_connections.<none|sts_testing|sts_enforce>.<success|failure>`,
`tls_failures.<type>`, `report_ledger.*` (connexions comptées, lots, comptes écrits, lots
rejoués, comptes écartés, échecs d'écriture, connexions perdues, en attente). Au journal, un
domaine destinataire n'apparaît que par son empreinte courte.

**Sonde** (« dégradé ») : écriture du registre en échec depuis plus de 5 minutes, connexions
perdues dans l'heure, domaine en `testing` ou `enforce` sans certificat pour `mta-sts.<domaine>`.

**Essais.** Bancs SurrealQL `tests/sts.test.surql` (cache, échec gardé, expiration, relecture,
politique servie, droits, écritures directes) et `tests/comptes_rapports.test.surql` (lot
ajouté, rejoué, additions, entrées refusées, droits, purge) ; essais Rust `tests/it/mta_sts.rs`
(faux serveur de politique par `OutboundClient::for_local_tests` : redirection, type, taille et
panne refusés ; faux MX et TLS d'essai : `enforce` refusé sans repli en clair, `enforce` livré
quand le TLS d'essai se dit vérifié, MX hors motif écarté, `testing` qui se replie, politique
gardée quand le serveur tombe, comptes écrits en base, lot rejoué sans double compte). Le succès
d'un TLS **réellement** vérifié n'est pas essayé : `WebPki` n'accepte que les autorités de
`webpki-roots` (autorité d'essai à venir, Q5) ; le refus réel d'un certificat d'essai est essayé
par `lyxal-groupware`.

## État actuel : rapports émis (sous-lot 7c du lot 7)

L'installation rend compte chaque jour aux domaines qui le demandent : rapport DMARC agrégé
(RFC 7489, annexe C) aux adresses `rua=` de la politique d'un domaine dont elle a **reçu** du
courrier, rapport TLS-RPT (RFC 8460) aux adresses du TXT `_smtp._tls` d'un domaine auquel elle a
**écrit**. Actif quand `[reports] enabled` de l'hôte est vrai, avec `organization`, `contact` et
`from` (`ReportIdentity`).

**Collecte DMARC.** À la décision DMARC d'un message reçu sur le port 25 (jamais par la route
locale), la session remet au registre du nœud (`ReportLedger::record_dmarc_outputs`) chaque
domaine `From:` dont la politique publiée porte au moins une adresse `rua=` en `mailto:` : clé
(jour UTC, domaine de la politique, adresse IP source, domaine `From:`, domaine de l'enveloppe ou
à défaut du `HELO`, disposition appliquée, résultats DMARC alignés de DKIM et SPF, résultats
bruts : 5 signatures DKIM au plus, SPF avec sa portée `mfrom` ou `helo`) et politique publiée
(`p`, `sp`, `pct`, `adkim`, `aspf`, `rua`). Un échec temporaire (`TempFail`) n'est pas compté. Les
comptes partagent le registre, la fréquence d'écriture (chaque minute, à l'arrêt) et les lots
rejoués sans double compte du 7b (`fn::mail_report_tally_flush`, `kind: dmarc`). Le premier compte
d'un jour ouvre le travail d'envoi `mail_report_job:⟨<sorte>_<AAAAMMJJ>_<domaine>⟩`, échu une heure
après la fin du jour.

**Envoi.** La tâche horaire `mail.report_send` (handler de l'hôte, `ReportSender`) réserve les
travaux dus (`fn::mail_report_due`, 100 par appel, 10 appels au plus), lit leurs comptes par pages
de 1 000 (`fn::mail_report_rows_read` ; 10 000 lignes au plus, au-delà rapport tronqué et compté),
puis :

1. destinations : DMARC, adresses `mailto:` de la dernière politique vue ; une adresse d'un autre
   domaine organisationnel n'est servie que si le TXT `<domaine>._report._dmarc.<destination>`
   commence par `v=DMARC1` (RFC 7489 §7.1) ; TLS, TXT `_smtp._tls` relu à l'envoi
   (`lyxal_mail_proto::tls_policy::discover_tlsrpt`), `mailto:` ou `https:` ; **deux destinations
   au plus** ;
2. écriture hors de la boucle asynchrone par `lyxal_mail_proto::report` (XML DMARC, JSON TLS-RPT,
   gzip, message avec pièce jointe nommée selon la RFC) ; identifiant du rapport déterministe
   (32 caractères de l'empreinte BLAKE3 du travail) ;
3. remise : `mailto:` par la file d'envoi (`fn::mail_submission_begin` puis `_commit`, origine `report`, clé
   d'idempotence tirée du travail et du rang : un travail repris ne dépose jamais deux fois) ;
   `https:` (TLS-RPT) par `lyxal_outbound` (`OutboundReportPoster` : destination choisie avec
   contrôle SSRF complet, `POST` `application/tlsrpt+gzip`, un seul essai, 30 s) ;
4. issue (`fn::mail_report_sent`) : `sent` dès qu'une destination est servie, `skipped` sans
   destination valable, `failed` sinon (DNS temporaire, file refusée, HTTPS en échec), repris
   une heure plus tard et clos au troisième essai. Une panne de la base arrête la passe.

**Origine `report` de la file.** Droit `mail.worker` (session système, compte de service), préparée et signée par le worker comme un dépôt ; expéditeur
et `From:` doivent être des expéditeurs des modules (`module_senders`) d'un même domaine actif
(sinon `MAIL_REPORT_SENDER_INVALID`) ; un seul destinataire, clé d'idempotence exigée ; compteur
`report_messages` de l'organisation du domaine expéditeur, plafond
`report_messages_per_day` de l'installation (5 000 par défaut ; au-delà, repris l'heure suivante) ;
ni événement `mail.submission.*` ni avis de non-remise.

| Fonction | Appelant | Rôle |
| :--- | :--- | :--- |
| `mail_report_tally_flush` | session système, `mail.worker` | lot de comptes TLS ou DMARC ; ouvre les travaux du jour |
| `mail_report_due` | idem | travaux dus, les plus anciens d'abord |
| `mail_report_rows_read` | idem | comptes d'un travail par pages |
| `mail_report_sent` | idem | issue d'un essai ; travail absent ou clos : `MAIL_REPORT_NOT_FOUND` |

Fonctions internes : `fn::mail_report_tally_item_check` (un compte d'un lot, contrôlé par les
primitives de `lyxal_core` appelées directement et `fn::validation_checks_report` : éléments d'un
lot du worker, décision du CTO du 2026-12-07 ; comptes d'un lot écrits en un seul
`INSERT … ON DUPLICATE KEY UPDATE`), `fn::mail_report_job_key`,
`fn::mail_report_emitted_purge` (appelée par la maintenance : comptes retirés 7 jours après la
clôture du travail, ou 30 jours après leur jour ; lots après 2 jours ; travaux clos depuis 30
jours ou restés en attente 36 jours). Aucune adresse de destination n'est gardée dans un travail :
seulement leur nombre et les envois de la file.

**Erreurs** (thème `rapports`) : `MAIL_REPORT_SENDER_INVALID`.

**Essais.** Bancs SurrealQL `tests/comptes_rapports.test.surql` (comptes DMARC, travaux,
réservation, pages, issues, purge, fonctions internes, droits) et `tests/envoi.test.surql` (origine `report` :
expéditeur, plafond, aucun événement) ; essais Rust `src/report/ledger.rs`, `src/report/send.rs`
et `tests/it/emitted.rs` (message reçu compté seulement quand la politique demande des rapports ;
rapports DMARC et TLS écrits, déposés, remis par le faux MX et le faux transport HTTPS, jamais
envoyés deux fois ; rapport sans destination valable écarté).

## État actuel : ARC (sous-lot 7d du lot 7)

ARC (RFC 8617) garde la trace de l'authentification d'un message quand un intermédiaire (liste,
transfert) le relaie et casse SPF ou DKIM. Toute la cryptographie passe par `lyxal_crypto`
(`DkimHeaderCanonicalizer`, `DkimBodyHasher`, `DkimSigningKey`, `DkimPublicKey`), sans primitive
nouvelle ni code de `mail-auth` (`src/auth/arc/`).

**Vérification** (port 25 et route locale, après DMARC) : ensembles `ARC-Authentication-Results`,
`ARC-Message-Signature`, `ARC-Seal` lus (un de chaque sorte par instance, instances 1 à `n`
continues, 50 au plus, `cv=none` pour l'instance 1 et `pass` au-delà), dernière
`ARC-Message-Signature` vérifiée comme une signature DKIM, chaque `ARC-Seal` de `n` à 1 (ensembles
1 à `i` en `relaxed`) ; clés par le résolveur, gardées le temps d'une vérification ; 20 s au
plus. Résultat `none` (aucun ensemble), `pass` ou `fail` (toute anomalie, panne DNS comprise),
écrit dans notre `Authentication-Results` : `arc=pass (i=1 d=<scelleur>) smtp.remote-ip=<IP>`
(sans `smtp.remote-ip` sur la route locale) ; mot gardé au journal de la transaction.

**Dérogation DMARC** (port 25 seulement, fermée par défaut) : DMARC `fail` avec une politique,
chaîne `pass`, domaine du dernier scelleur dans `arc_trusted_sealers` (réglage de
l'installation, `fn::mail_settings_set`, 50 domaines au plus, vide par défaut ; lu par chaque
nœud avec un cache de 60 s, liste précédente gardée si la lecture échoue) et
`ARC-Authentication-Results` de ce scelleur qui montre `dmarc=pass` pour le domaine du `From`
(résultats lus selon la RFC 8601 §2.2 : espaces repliés et commentaires permis autour de `=` et
du `/` de version) :
message accepté, disposition `none` au rapport DMARC émis avec la raison `local_policy` et le
commentaire `arc=pass as[i].d=<domaine> as[i].s=<sélecteur>` (clé `reason` des comptes DMARC).

**Scellement** des transferts d'alias et des redirections Sieve, à la préparation par le worker
(`fn::mail_queue_prepare` accepte ces origines : préfixe seul, l'adresse de retour du dépôt est
gardée) : message de l'auteur jamais modifié ni signé ; instance `n+1` placée devant (`ARC-Seal`,
`ARC-Message-Signature`, `ARC-Authentication-Results`), scellée en `rsa-sha256` par la clé RSA
active du domaine de l'alias ou du compte ; `ARC-Authentication-Results` = notre
`Authentication-Results` de la réception, écrit sous l'`authserv-id` de l'installation
(`smtp.authserv_id`, le même sur tous les nœuds : un message reçu par un nœud et scellé par un
autre garde ses résultats ; un `Authentication-Results` reçu à ce nom est retiré à la réception
et à la route locale, celui qui porterait le nom d'un nœud n'est jamais recopié), à
défaut `none` ; `cv=none` pour l'instance 1, sinon `pass` si notre réception a vu la chaîne `pass`,
`fail` autrement (le sceau ne couvre alors que notre ensemble) ;
chaîne de 50 instances ou close (`cv=fail`) jamais prolongée.

**Mesures** : réception `arc.none`, `arc.pass`, `arc.fail`, `arc_overrides` ; envoi
`arc_sealed`, `arc_unsealed_no_key`, `arc_unsealed_chain_ended`, `arc_unsealed_unreadable`.
Aucune adresse, aucun domaine, aucune IP dans les mesures ni le journal.

**Essais.** `src/auth/arc/tests.rs` (chaînes publiées de `mail-auth`, lues dans
`crates/lyxal_crypto/tests/fixtures/arc/`, chaînes altérées, structure, scellement puis
vérification sur trois instances, limite de 50, dérogation), `tests/reglages.test.surql`
(`arc_trusted_sealers`), `tests/comptes_rapports.test.surql` (raison des comptes DMARC),
`tests/retours.test.surql` (préparation d'un transfert) et `tests/it/arc.rs` (transfert scellé
remis au faux MX, chaîne vérifiée ; reçu de nouveau au port 25 sous `p=reject` : refusé, puis
accepté avec le domaine de l'alias en scelleur de confiance, raison au rapport DMARC).

## État actuel : REQUIRETLS (sous-lot 7f du lot 7)

`REQUIRETLS` (RFC 8689) : l'expéditeur exige que son message ne voyage qu'en TLS vérifié vers
des serveurs au nom validé ; `TLS-Required: No` (même RFC, §3) demande au contraire qu'il passe
malgré une politique TLS cassée chez le destinataire. Décisions d'exécution : § « Lot 7 :
décisions du CTO et bilan ».

**Réception** (port 25, dépôt 587 et 465) : `REQUIRETLS` annoncé dans `EHLO` seulement sur une
session chiffrée ; `MAIL FROM … REQUIRETLS` hors TLS refusé `530 5.7.10` ; accepté, il est
rangé avec l'envoi (`mail_submission.require_tls`, dépôt authentifié) ou recopié sur ce que le
message fait repartir : transfert d'alias (port 25 et route locale), redirection et réponse
d'absence Sieve, avis de refus d'un filtre. Rien n'en est gardé avec un message remis en boîte.

**Dépôt** : `fn::mail_submission_begin` reçoit `require_tls` et `tls_required_no` (booléens,
faux par défaut) ; exclusifs, `tls_required_no` réservé à l'origine `submission`, `require_tls`
refusé à un rapport émis (`MAIL_INVALID_PARAMETERS`). Au dépôt authentifié, `TLS-Required: No`
est honoré s'il y a un seul champ `TLS-Required` de valeur `No`, et jamais sous `REQUIRETLS`.

**Envoi d'un envoi `require_tls`** (worker d'envoi) :

* MX au **nom validé** : lecture des MX signée (DNSSEC, `[outbound] dane`), ou MX conforme à une
  politique MTA-STS `enforce` ou `testing` ; sinon `451 4.7.10`, sans connexion.
* **TLS vérifié** : TLSA utilisables (DANE), sinon autorités de `webpki-roots` avec le nom du MX ;
  jamais de repli (même en `testing`), jamais de TLS non authentifié (TLSA inutilisables).
* Le serveur doit annoncer `REQUIRETLS` ; le paramètre est alors transmis. Sinon MX suivant,
  puis `451 4.7.30` (serveur sans `REQUIRETLS`) ou `451 4.7.10` (aucun TLS vérifié) ;
  destinataires retenus, puis à l'expiration `5.7.30` ou `5.7.10` et avis à l'expéditeur.
* Relais : TLS vérifié et `REQUIRETLS` exigés de lui. Route locale : remise permise.
* Expéditeur vide (avis, réponse d'absence) : nom validé et TLS vérifié exigés, annonce de
  `REQUIRETLS` non exigée (RFC §5), paramètre transmis si elle est faite.
* Avis d'un tel envoi : `RET=HDRS` forcé, avis lui-même `require_tls`.

**`TLS-Required: No`** : ni MTA-STS ni DANE pour cet envoi, TLS opportuniste ; non compté aux
rapports TLS émis.

**Mesures** : réception `requiretls_accepted`, `requiretls_refused` ; envoi `requiretls_sent`,
`requiretls_recipients_held.tls|unsupported`, `tls_required_no_recipients`. Aucun nom ni adresse.

**Essais.** `lyxal_mail_proto` (`tests/smtp_auth.rs`, `smtp_commands.rs`, `smtp_responses.rs`,
`smtp_client.rs` : paramètre lu, annonce, commande écrite) ; `tests/envoi.test.surql` (rangement,
lecture, refus) et `tests/file.test.surql` (réservation, codes à l'expiration) ;
`tests/it/requiretls.rs` (faux MX et TLS d'essai : nom validé par DNSSEC ou par MTA-STS `testing`,
serveur sans `REQUIRETLS` → `4.7.30`, nom non validé → `4.7.10` sans connexion, aucun repli,
`TLS-Required: No` sous une politique `enforce`, avis réduit aux en-têtes, refus hors TLS et
drapeau recopié sur un transfert d'alias).

## État actuel : DANE à l'envoi (sous-lot 7e du lot 7)

DANE pour SMTP (RFC 7672) : un domaine destinataire dont la zone est signée (DNSSEC) publie les
certificats de ses MX en enregistrements TLSA (`_25._tcp.<MX>`) ; l'envoi exige alors TLS et
vérifie le certificat présenté par ces enregistrements. Aucune cryptographie dans ce module : les
enregistrements sont contrôlés et le certificat vérifié par `lyxal_crypto`
(`TlsaRecord::from_parts`, `DaneTlsa`, `TlsServerVerification::Dane`).

**Réponses validées** (`src/dns/`, décision W2) : `lyxal_mail` ne valide pas DNSSEC lui-même ; il
croit le bit `AD` d'un résolveur qui valide sur la même machine (Unbound, Knot Resolver).
`[dns] dnssec = "trust_ad"` (défaut `off`) exige des serveurs explicites, tous en boucle locale
ou nommés dans `[dns] trusted_ad_servers` (8 au plus). Lectures `mx_secure`,
`addresses_secure`, `tlsa`, `cname_secure` (premier maillon d'une suite) du `MailResolver` : question avec `DO` et `AD`, sans cache propre,
réponse `{ records, secure, target }` (dernier nom d'une suite de `CNAME`). Sonde
(`DnssecProbeWorker`, worker `lyxal_mail:mail.dnssec_probe`) : `SOA` de la racine au démarrage
puis toutes les 10 minutes ; tant qu'elle ne voit pas de réponse validée, DANE est suspendu
(envoi en MTA-STS ou opportuniste) et la sonde de santé du module passe à « dégradé ».

**Envoi** (`src/tls_policy/dane.rs`, worker d'envoi ; vers les MX seulement, jamais le relais ni
la route locale ; `OutboundConfig::dane`, `[outbound] dane` de l'hôte) :

* MX du domaine lus en réponse validée : non signés → aucun DANE ; panne → échec temporaire
  (`4.4.3`) ; aucun MX → adresses du domaine.
* Pour chaque MX : adresses validées (non signées → aucun DANE pour ce MX), puis TLSA au nom
  final d'une suite de `CNAME` entièrement signée, puis au nom du MX. Suite de `CNAME` non
  signée (zone d'un hébergeur) : premier maillon lu seul (`cname_secure`) ; signé → TLSA au
  seul nom du MX, sinon aucun DANE (RFC 7672 §2.2.2). TLSA utilisables (DANE-TA, DANE-EE) →
  `STARTTLS` exigé et vérification `Dane`, MX suivant en cas d'échec, **jamais de repli** ; TLSA
  signés mais tous inutilisables → `STARTTLS` exigé sans authentification (`tlsa-invalid`) ;
  lecture validée en échec → MX écarté (`dnssec-invalid`). Aucun MX joint : `451 4.7.5`
  « DANE: no MX with valid TLS », destinataires retenus.
* Noms de référence d'un certificat DANE-TA (RFC 7672 §3.2.2) : base TLSA, nom du MX, domaine
  destinataire et sa forme après `CNAME` (gardés pendant la lecture des MX, `DaneNextHop`).
* **DANE prime sur MTA-STS** (RFC 8461 §2) : un MX protégé par ses TLSA est retenu même hors des
  motifs d'une politique `enforce` et n'est vérifié que par eux.
* Résultat noté `last_result.tls.policy = "tlsa"` ; connexions neuves comptées pour TLS-RPT sous
  le type de politique `tlsa` (identifiant : empreinte BLAKE3 du MX et des enregistrements ;
  lignes `3 1 1 <hex>` de 260 caractères au plus ; `mx-host` : le MX).

**Mesures** : `policy_connections.dane.success|failure`, `dnssec_lookups.secure|insecure|failed`,
`dane_suspended`, `dane_recipients_held`, `tls_failures.tlsa-invalid|dnssec-invalid`. Aucun nom
ni adresse.

**Essais.** `src/tls_policy/dane.rs`, `src/dns/` (résolveur statique : zones signées, `CNAME`,
état DNSSEC ; réglages du résolveur), `src/report/` (comptes et document `tlsa`),
`tests/comptes_rapports.test.surql` et `tests/file.test.surql` (type `tlsa`, résultats
`tlsa-invalid` et `dnssec-invalid`), `tests/it/dane.rs` (faux résolveur qui pose `AD`, faux TLS
qui reçoit la vérification `Dane` : DANE-EE remis, refus sans repli, zone non signée, réponse
`Bogus` des TLSA ou des MX, TLSA inutilisables, priorité sur MTA-STS `enforce`, résolveur qui ne
valide pas). Vérification réelle des certificats par les TLSA : essais de `lyxal_crypto` et de
l'hôte.

## État actuel : anti-spam, socle SurrealQL (sous-lot 11b du lot 11)

Lot 11 réalisé (sous-lots 11a à 11f). Les décisions J1 à J81 du CTO sont appliquées dans le code
et décrites ici ; leur texte complet est dans l'historique Git du plan du lot.
Le sous-lot 11b pose les données, les règles et les fonctions en SurrealQL ; l'analyse est dans
`lyxal_mail_proto::spam` (11a), l'étape de la remise (11c) puis le classifieur et l'apprentissage
(11d), la réputation et les listes d'expéditeurs (11e) puis la quarantaine (11f) aux sections
suivantes.

**Tables.** `mail_spam_model` (`schema/29`, `mail_spam_model:<clé de l'organisation>`) : clé de
hachage scellée (`enc:v2`, lisible du seul compte de service), taille de la table des poids
(`bits`, 16 à 22), version, fichier courant et fichiers à supprimer (`object`, `retired`),
fichiers annoncés avant leur écriture et pas encore validés (`writing`),
compteurs d'échantillons sains et indésirables (tenus par la garde), dates d'entraînement et
d'étiquette changée (`relabeled_at` : réentraînement complet dû), bail de
l'entraîneur (`lease`, génération incrémentée par la base), date de remise à zéro.
`mail_spam_sample` (`schema/30`, `⟨<compte>_<contenu>⟩`) : étiquette (`ham`, `spam`), source
(`move`, `copy`, `keyword`, `feedback`, `reply`, `release`, et `trap` : message d'une adresse piège,
sans compte ni contenu, `⟨trap_<organisation>_<empreinte>⟩`), état (`pending`, `trained`), traits
(octets, 256 Kio au plus), identités de réputation (8 au plus), étiquette déjà comptée (`applied`),
bail, échéance. `mail_spam_reputation` (`schema/31`, `⟨<compte>_<empreinte>⟩`) : sorte d'identité,
comptes sains et indésirables, deux dernières étiquettes. `mail_spam_sender` (`schema/32`) :
expéditeur approuvé ou bloqué d'un compte ou de l'organisation (`scope_key` calculé, unique par
valeur ; 500 par compte, 5 000 par organisation). `mail_quarantine` (`schema/33`) : message
retenu, lecteur de son contenu (section « quarantaine »).

**Droits** (décisions J14, J19, M11). Le titulaire lit et écrit ses listes, ses échantillons
(réétiquetage seulement : état `pending`, sans bail, traits et identités inchangés) et sa
quarantaine ; `mail.domain.manage` règle son organisation, gère la liste de l'organisation, lit
l'état du modèle et le remet à zéro, sans lire échantillons, quarantaine ni listes des comptes ;
le compte de service (`mail.worker`) prépare les verdicts, apprend et écrit le modèle. Les gardes
(`fn::mail_spam_refusal`, `fn::mail_spam_counters_apply`) refusent toute écriture incohérente
(`MAIL_WRITE_FORBIDDEN`) et tiennent les compteurs et les lecteurs des contenus.

**Réglages** (`mail_settings`, valeurs par défaut) : de l'installation, `spam_dnsbl` (aucune
zone), `spam_dnsbl_key`, `spam_model_bits` (20), `spam_min_samples` (100), conservation des
échantillons (180 jours) et de la quarantaine (30 jours) ; de l'organisation, sinon de
l'installation, `spam_enabled` (vrai), `spam_junk_score` (5,0), `spam_quarantine_score` et
`spam_reject_score` (absents : désactivés), `spam_scores` (surcharges, celles de l'organisation
l'emportent), `spam_learning`, `spam_learn_replies` et `spam_traps` (vrais).

**Apprentissage.** Un déplacement vers un dossier de rôle `junk` (ou une copie) écrit un
échantillon indésirable ; un déplacement hors de « Junk » vers un dossier qui n'est ni `junk` ni
`trash`, un échantillon sain ; les mots-clés `$junk` / `junk` et `$notjunk` / `nonjunk` ajoutés
font de même (`fn::mail_message_move`, `_copy`, `_flags_set`, dans la même transaction) ;
`fn::mail_spam_feedback` est le retour explicite du titulaire. À la remise,
`fn::mail_delivery_commit` range `reception.spam`, pose `$junk` dans le dossier « Junk » d'un
verdict `junk` et écrit l'échantillon sain d'une réponse reconnue (`learn`). Le worker réserve
les échantillons (`fn::mail_spam_sample_claim`), range leurs traits et compte leur réputation une
fois par étiquette (`fn::mail_spam_sample_record`), tient le bail du modèle
(`fn::mail_spam_model_claim`) et en écrit les versions (`fn::mail_spam_model_commit`). Lectures
propres au compte de service (`functions/mail_spam_training.surql`) : `fn::mail_spam_model_open`
(modèle courant et sa clé scellée, pour le cache d'un nœud), `fn::mail_spam_sample_page`
(échantillons gardés d'une étiquette, les plus récents d'abord), `fn::mail_spam_retrain_due`
(modèles à réentraîner ou à nettoyer), `fn::mail_spam_training_backlog` (retard, pour la sonde).
`fn::mail_spam_prepare` rend, pour les comptes destinataires d'un message, les réglages, la
version du modèle, les listes, la réputation connue et la réponse reconnue ;
`fn::mail_spam_sent_record` compte saines les adresses à qui un compte écrit.

**Purges.** `fn::mail_delivery_purge` retire aussi les échantillons échus et la réputation sans
écriture depuis 365 jours ; `fn::mail_account_purge_step` efface les données anti-spam d'un compte
avant ses contenus ; la suppression d'une organisation emporte modèle, échantillons, réputation,
listes et quarantaine.

**Rust.** Types `Spam*` de `lyxal_mail::models` (`models/spam.rs`), `SpamResult` et
`DeliveryLearn` de la remise, enveloppes d'une ligne `MailStore::spam_*`.

## État actuel : anti-spam, étape de la remise (sous-lot 11c du lot 11)

`lyxal_mail::spam` (`SpamEngine`, `SpamSettings`, `SpamServices`, `SpamEvidence`, `SpamMetrics`)
branche le moteur de `lyxal_mail_proto::spam` dans l'étape « anti-spam » de la chaîne de remise
(`DeliveryPipeline::with_spam`), après l'antivirus et avant Sieve. Sans moteur (nœud sans DNS,
`[spam] enabled = false`), tout message est remis avec le verdict `not_scanned`.

**Champ.** Réception du port 25 et route locale entre organisations (`ReceivedMessage::analysis`
porte les résultats SPF, DKIM, ARC, DMARC, nom inverse, EHLO et adresse du client). Ne sont pas
analysés : une transaction qui ne vise que des adresses de rapport, un avis composé par le
serveur, le dépôt authentifié, le dépôt du titulaire, les copies et déplacements.

**Analyse.** Une par message, sur les octets reçus, dans une seule tâche bloquante
(`spawn_blocking`) dont la mémoire est réservée sur le budget du nœud : lecture du message et de
ses textes (bornes `[spam]`), questions DNS remises à la boucle asynchrone, étiquettes. Échéance
de 200 ms hors DNS : dépassée, les étiquettes déjà posées sont gardées (`analysis_timed_out`).

**Questions DNS.** Existence (A, AAAA, MX) et listes DNS, par le résolveur du nœud, 16 en vol,
1,5 s au plus pour toutes ; une question sans réponse à temps vaut « inconnu ». Listes
**désactivées par défaut** : l'exploitant active dans `spam_dnsbl` (installation) celles qu'il a
le droit d'interroger, parmi les six du catalogue (`zen.spamhaus.org`, `dbl.spamhaus.org`,
`multi.surbl.org`, `multi.uribl.com`, `list.dnswl.org`, `dwl.dnswl.org`) ; une autre zone est
ignorée, comptée et signalée au journal. Bornes par message : l'adresse du client pour les
listes d'adresses IP, 10 domaines et adresses, 20 liens. Une réponse hors de `127.0.0.0/8` ne
pose aucune étiquette (`refused`). Clé Spamhaus DQS : chemin `spam_dnsbl_key` lu dans
`lyxal_secrets`, gardée 5 minutes, jamais journalisée ; déclarée mais illisible, les zones
Spamhaus ne sont pas interrogées (jamais de repli sur les miroirs publics). Route locale :
aucune question DNS.

**Verdict.** Un par compte destinataire : seuils et surcharges de son organisation, rendus par
`fn::mail_spam_prepare`, et probabilité du classifieur pour lui (section suivante). Un verdict de
l'organisation, sans les habitudes d'aucun compte, décide des transferts de ses alias (sans
compte servi : réglages effectifs, règles seules). `ham` : boîte de
réception. `junk` : dossier de rôle `junk` et mot-clé `$junk`. Au-delà de
`spam_quarantine_score` : retenu hors des boîtes (section « quarantaine »). Au-delà de `spam_reject_score` : refus,
quarantaine ou « Junk » (ci-dessous). Rangé dans `mail_message.reception.spam` (`verdict`, `score`, `percent`).
Organisation qui a coupé l'anti-spam, mémoire épuisée, message illisible, panne de l'analyse ou
de la lecture des réglages : `not_scanned`, remise normale, comptée par motif — l'anti-spam ne
refuse ni ne retarde jamais un message par sa propre panne.

**Refus SMTP.** `550 5.7.1 Message refused` (texte neutre), au port 25 seulement et jamais pour
une transaction qui porte une adresse de retour ou de rapport : quand tous les destinataires à
compte ne servent que des comptes qui refusent et qu'aucun alias ne transfère, ou quand aucun compte
n'est servi et que tous les alias qui transfèrent jugent le message indésirable. Sinon `250`, et
le message refusé par un compte est retenu en quarantaine si son organisation en a le seuil,
sinon rangé en « Junk ». La route locale ne refuse jamais
pour ce motif. Un avis reçu sur une adresse de retour est analysé et compté, jamais refusé ;
le message reçu lui-même est déposé dans la boîte du compte qui avait écrit, en « Junk » (avec
`$junk`) si ce compte le juge indésirable. Un avis composé par le serveur n'est pas analysé.

**Transferts d'alias.** Un message jugé indésirable par l'organisation de l'alias n'est pas
transféré vers l'extérieur (`ForwardResult::Junk`, compté) ; les copies locales vont en « Junk ».

**En-têtes.** `X-Spam-Status: Yes|No, score=<s>, required=<seuil>` et `X-Spam-Score: <s>` après
notre `Return-Path`, un contenu par résultat distinct ; tout `X-Spam-*` reçu est retiré. Aucune
étiquette dans le message.

**Sieve.** Le script lit la copie marquée ; `spamtest` et `spamtestplus` lisent le pourcentage
du verdict. Un `fileinto "INBOX"` ou un `keep` écrit par le script l'emporte sur « Junk »
(`Action::Keep.explicit` de `lyxal_mail_proto`), jamais sur la quarantaine DMARC ; redirections
et réponses d'absence sautées pour un message indésirable.

**Mesures** (`SpamEngine::snapshot`, section `mail.spam` de `/metrics`), sans adresse, domaine,
adresse IP ni sujet : `analysed`, `not_scanned.<motif>`, `analysis_timed_out`,
`verdict.<classe>`, `score.<palier>`, durées et comptes des temps (`phase1`, `dns`, `phase3`,
`prepare`), `dns.exists.<sorte>.<issue>`, `dns.dnsbl.<liste>.<issue>` (`listed`, `clean`,
`timeout`, `error`, `refused`, `skipped`), `tag.<règle>` (noms du jeu embarqué seulement),
`dnsbl_zones_ignored`, `smtp_refused`, `reject_downgraded`, `headers_skipped`, `forwards_skipped` ; la réception
compte `messages_refused.spam` et `forwards_junk`. **Journal** : une ligne par organisation
jugée (empreinte de la remise, score, verdict, cinq règles principales, durée). **Sonde**
(`MailHealthCheck::with_spam`) : « dégradé » quand plus de la moitié des questions aux listes
DNS ont échoué ou été refusées sur 5 minutes (10 questions au moins).

**Essais** : `tests/it/antispam.rs` (session SMTP réelle, faux résolveur) et essais des modules
`spam`, `delivery`, `sieve`.

## État actuel : anti-spam, classifieur et apprentissage (sous-lot 11d du lot 11)

Un modèle par organisation, appris des gestes de ses utilisateurs, ajoute au score une étiquette
`PROB_SPAM_*` ou `PROB_HAM_*` (de -8 à +8 points par défaut, surchargeable par `spam_scores`).
Actif avec `SpamServices::learning` (`SpamLearning` : dépôt, clés « fichiers », nom du nœud) et à
partir de `spam_min_samples` échantillons sains **et** autant d'indésirables. Tout refus ou panne
du classifieur laisse les règles juger seules, compté.

**Clé et traits.** Chaque jeton d'un message (`lyxal_mail_proto::spam::classifier`) devient les 64
premiers bits de son HMAC-SHA256 (`lyxal_crypto`) sous la clé de l'organisation, tirée par
`OsRng`, scellée par sa clé « fichiers » et rangée dans `mail_spam_model.key`. Les jetons ne
quittent pas la mémoire ; base et fichier ne portent que des empreintes. Deux organisations n'ont
ni clé, ni fichier, ni poids communs.

**Remise.** Traits hachés une fois par organisation, hors de la boucle asynchrone, puis une
probabilité par compte. Le modèle vient du cache du nœud (`[spam] model_cache_bytes`, poids
seuls, le moins récemment employé retiré) ; absent, il est demandé au worker et le message est
jugé sans lui, sans attendre. Une version plus ancienne sert en attendant la nouvelle, jamais une
version d'avant une remise à zéro (`reset_at`).

**Apprentissage en ligne** (`SpamTrainWorker`, worker `lyxal_mail:mail.spam_train`, criticité
`Optional`, un par nœud). Un lot de `[spam] train_batch` échantillons est réservé ; par
organisation, sous le bail du modèle : contenus lus et déchiffrés, nos en-têtes de réception
retirés (le message est appris tel qu'il a été reçu), traits hachés, lot équilibré par les
échantillons récents de l'étiquette qui manque (1 024 au plus), état mis à jour, fichier écrit
dans le bucket chiffré du courrier (`spam-model/…`), version validée sous la génération du bail,
puis échantillons marqués appris avec leurs traits. Un contenu effacé ou illisible est marqué
appris sans traits ; une panne du stockage laisse l'échantillon à reprendre. Fichier de modèle
perdu ou illisible : modèle reconstruit des traits gardés. Sans travail, le worker attend
`train_interval_seconds`.

**Réentraînement complet** (`SpamTrainer::retrain_due`, tâche `mail.spam_retrain` de l'hôte, toutes
les 12 heures) : quand une étiquette a changé, modèle neuf appris des traits gardés (50 000 au
plus par étiquette, les plus récents), classes à égalité. Les fichiers des versions remplacées
sont supprimés au bail suivant, pas à l'instant du remplacement (un nœud peut les lire).

**Arrêt brutal** entre l'écriture d'un fichier de modèle et sa validation (décision J50). La clé du
fichier est annoncée sous le bail avant l'écriture (`fn::mail_spam_model_claim`, `writing`) et
retirée par la validation de la version, dans la même écriture. Le bail suivant, pris par
l'apprentissage ou par la tâche `mail.spam_retrain`, supprime tout fichier annoncé et jamais
validé ; il ne touche ni un fichier courant ou retiré, ni un fichier en cours d'écriture, ni un
fichier qui n'a pas été annoncé. Une clé sans fichier est oubliée après trente minutes (deux baux).

**Réponse reconnue.** Un message jugé sain qui cite (`In-Reply-To`, `References`) un message du
dossier « Envoyés » du compte est appris sain, si `spam_learning` et `spam_learn_replies` le
permettent ; jamais un message que DMARC met en quarantaine.

**Mesures**, sans mot, adresse, domaine ni organisation : `classifier.<issue>` (`consulted`,
`inactive`, `not_cached`, `no_tokens`, `failed`), `classifier.<étiquette>`, durées `classify`,
`model_load`, `train_batch`, `retrain`, `model_cache.models`, `model_cache.bytes`,
`learning.<compteur>` (échantillons par étiquette, rejoués, illisibles, remis à plus tard ;
versions, réentraînements, échecs, fichiers supprimés). **Sonde** : « dégradé » quand un
échantillon attend depuis plus d'une heure ou après trois réentraînements de suite en échec.

Mesures du 2026-12-25 (4 cœurs partagés, base embarquée ; code du dépôt compilé en `opt-level`
3, dépendances en `opt-level` 1 ; essais ignorés `spam_learning_measures`, `classifier_measures`
et `token_influence_measure`) :

| Mesure | Résultat | Objectif |
| :--- | :--- | :--- |
| Hachage HMAC de 5 000 mots distincts et prédiction (moyenne) | 2,0 à 2,2 ms pour un compte ; 0,1 ms de plus au second | ≤ 0,5 ms par compte de plus : tenu |
| Lecture MIME, analyse sans réseau et jetons du même message | 5,9 à 6,6 ms ; avec la ligne précédente, environ 8,5 ms | 4 ms au p95 pour jetons, hachage et prédiction : non établi (jetons non mesurés à part, p95 non relevé) |
| État de l'entraîneur en mémoire | 1 Mio (2^16), 16 Mio (2^20), 64 Mio (2^22) | ≤ 24 Mio à 2^20 : tenu |
| Poids en cache | 256 Kio, 4 Mio, 16 Mio | 4 Mio à 2^20 : tenu |
| Fichier du modèle, 2^20 | 0,6 Mo après 200 messages ; 12 Mio au plus | — |
| Lot en ligne de 200 échantillons de 10 Kio | 7,9 à 8,5 s, dont 7 s d'ouverture des contenus par `lyxal_storage` (environ 35 ms chacun, l'un après l'autre sur la base embarquée) ; calcul du modèle : 20 ms | ≤ 2 s : **non tenu** |
| Réentraînement de 10 000 échantillons gardés | 10,9 s, dont 0,9 s de calcul | ≤ 60 s : tenu |
| Traits rangés d'un échantillon de 1 460 mots | 17 Kio | — |

Influence d'un mot que le compte 1 marque indésirable, sur la probabilité d'un message sain
ordinaire qui le porte (150 messages de chaque sorte appris avant) :

| Fois marqué | Compte 1 | Compte 2 (a déjà appris) | Compte neuf |
| :--- | :--- | :--- | :--- |
| 0 | 0,004 | 0,005 | 0,012 |
| 5 | 0,13 | 0,010 | 0,049 |
| 20 | 0,63 | 0,024 | 0,13 |
| 50 | 0,73 | 0,023 | 0,14 |

Un compte ne fait donc pas basculer le courrier ordinaire des autres. Un message fait du seul mot
marqué bascule en revanche pour tous (0,75 au compte 2 après 5 marques, 0,95 après 50) : c'est
l'effet voulu d'un modèle d'organisation.

**Essais** : `tests/it/spam_learning.rs` (apprentissage par déplacements et changement de verdict,
second nœud, organisations isolées, réponse, étiquette changée, contenus et fichiers perdus, nœud
arrêté, remise à zéro, fichier jamais validé), banc `tests/antispam.test.surql`.

## État actuel : anti-spam, réputation et listes d'expéditeurs (sous-lot 11e du lot 11)

Après les règles et le classifieur, trois signaux propres à **chaque compte** s'ajoutent au score :
ce qu'il sait de l'expéditeur, ses listes, et le fait d'avoir lui-même écrit. Tous passent par
`fn::mail_spam_prepare`, le même aller-retour que les réglages.

**Expéditeur authentifié.** Le domaine de `From` a `dmarc=pass`, ou une signature DKIM réussie a
le même domaine d'organisation. Un message à plusieurs auteurs ne l'est jamais et n'a pas de
réputation d'auteur.

**Réputation** (`lyxal_mail::spam::reputation`, d'après Mox `reputation.go`). Identités : adresse,
domaine et domaine d'organisation de l'auteur (séparés selon qu'il est authentifié ou non),
domaines DKIM (2 au plus), domaine SPF de `MAIL FROM`, réseau du client (`/24`, `/48`, jamais sur la route
locale), adresses à qui le compte a écrit. La base n'en garde que des empreintes HMAC-SHA256 de 128
bits, sous la clé de l'organisation et liées au compte : ni adresse, ni domaine, ni adresse IP, et
rien de commun entre deux comptes. Huit fiches au plus sont lues par compte, par identifiant.
Le premier historique trouvé, du plus précis au plus vague, donne **une** étiquette :

| Historique | Règle | Étiquettes (points) |
| :--- | :--- | :--- |
| Même adresse, même état d'authentification | les deux derniers messages : indésirable si les deux (ou le seul) le sont | `REP_SENDER_HAM` (-5), `REP_SENDER_SPAM` (6) |
| Adresse d'habitude authentifiée, qui ne l'est pas | usurpation probable | `REP_SENDER_SPOOF` (4) |
| Le compte a écrit à cette adresse | sain | `REP_SENT_TO` (-5) |
| Domaine, puis domaine d'organisation (jamais pour une messagerie grand public) | sain au-delà de 80 % ; indésirable sans aucun message sain et à partir de 5 messages | `REP_DOMAIN_HAM` (-3), `REP_DOMAIN_SPAM` (4) |
| Signatures DKIM et SPF | idem | `REP_AUTH_HAM` (-2), `REP_AUTH_SPAM` (3) |
| Réseau du client | concluant à partir de 5 messages, sinon ignoré | `REP_IP_HAM` (-1), `REP_IP_SPAM` (2) |

Un signal qui ne conclut pas, ou un signal sain tiré d'un auteur non authentifié (falsifiable),
vaut `REP_HAM_LOW` (-1) ou `REP_SPAM_LOW` (2). Les compteurs montent à l'apprentissage d'un
échantillon, une fois par étiquette, et se corrigent quand elle change. Aucun verdict automatique ne
les écrit. Réputation illisible (panne, pas de clé) : message jugé sans elle, compté.

**Adresses à qui le compte a écrit.** Après la remise d'un dépôt authentifié au serveur du
destinataire, le worker d'envoi compte l'adresse saine (`fn::mail_spam_sent_record`) ; jamais pour
l'envoi d'un module, un transfert, une réponse d'absence ou un avis. Une panne est comptée et ne
rejoue jamais l'envoi.

**Réponse à un message envoyé** (reconnue au 11d) : `TRUSTED_REPLY`, d'un expéditeur authentifié
seulement. Le message n'est appris sain que s'il est jugé sain **sans** ce signal, et pas d'un
expéditeur bloqué.

**Listes** (`fn::mail_spam_sender_add`, `_list`, `_remove` ; décision J13). Adresse ou domaine
(`@exemple.fr`, sous-domaines compris ; forme ASCII `xn--…` pour un domaine accentué). Approuvé :
`USER_ALLOW` (-20), seulement pour un expéditeur authentifié. Bloqué : `USER_BLOCK` (10), et
« Junk » au moins, jamais un refus de ce seul fait. Le blocage l'emporte. La liste de
l'organisation vaut pour tous ses comptes et pour les transferts de ses alias.

**Adresses pièges** (décision J18). `fn::mail_address_create({ kind: "trap" })` : adresse sans
compte ni cible, publiée là où seul un robot la lit ; `postmaster` et `abuse` ne peuvent pas en être
(`MAIL_ADDRESS_RESERVED`). Un message reçu au port 25 y est accepté (`250`), appris indésirable
pour l'organisation puis écarté : seuls ses traits hachés sont gardés, sans compte, contenu ni
réputation, une fois par message et 200 fois au plus par 24 heures. L'exemplaire que le même
message destine à un compte de l'organisation prend `SPAM_TRAP`. Réglage `spam_traps` (vrai) : faux,
le message est accepté et écarté sans rien apprendre. Un message venu de la route locale n'apprend rien.

Toutes ces étiquettes se règlent par `spam_scores` ; leurs points par défaut sont dans
`lyxal_scores.txt` de `lyxal_mail_proto`.

**Mesures**, sans adresse, domaine ni organisation : `tag.<étiquette>`, `reputation.sent`,
`reputation.sent_failed`, `reputation.unavailable`, `traps.<issue>` (`recorded`, `known`, `limit`,
`disabled`, `stale`, `not_learned`, `failed`).

`fn::mail_spam_prepare` lit pour tout le lot de comptes à la fois (sous-lot 11f). Mesures du
2026-12-25, ancienne et nouvelle version à la suite sur le même serveur `surreal` 3.3.4 en mémoire
(100 appels, jeton d'une session, charge de la machine 1,5 à 2,5) :

| Comptes, fiches de réputation par compte, messages cités | Avant (médiane / p95) | Après | Objectif (p95) |
| :--- | :--- | :--- | :--- |
| 1, 0, 0 | 8,6 / 10,3 ms | 6,9 / 8,7 ms | ≤ 5 ms : **non tenu** |
| 1, 8, 2 | 11,2 / 13,5 ms | 9,5 / 13,6 ms | ≤ 5 ms : **non tenu** |
| 64, 0, 0 | 67,7 / 77,1 ms | 21,2 / 31,2 ms | ≤ 40 ms : tenu |
| 64, 8, 0 | 147 / 160 ms | 40,2 / 46,9 ms | ≤ 40 ms : **non tenu de peu** |
| 64, 8, 2 | 188 / 214 ms | 80,4 / 86,4 ms | ≤ 40 ms : **non tenu** |
| 64, 8, 16 | non mesuré | 339 / 382 ms | ≤ 40 ms : **non tenu** |

Le reste vient des messages cités : une lecture d'index par compte et par `Message-ID` (128 lectures
pour 64 comptes et 2 citations). Les grouper demanderait un index sur `message_id` seul, payé à
chaque message écrit et partagé entre comptes : écarté. Ce cas est celui d'un alias qui vise toute
une organisation. Réponses identiques à l'ancienne version sur les huit cas comparés. Essai ignoré
`reputation_measures`.

**Essais** : cas de Mox transposés (`src/spam/reputation/tests.rs`), `tests/it/antispam.rs` (listes,
adresses écrites, pièges, avis sur une adresse de retour), `tests/it/spam_learning.rs` (réputation
apprise et corrigée), bancs `antispam`, `adresses` et `reglages`.

## État actuel : anti-spam, quarantaine (sous-lot 11f du lot 11)

Au-delà de `spam_quarantine_score`, un message est **retenu hors des boîtes** au lieu d'aller en
« Junk ». **Désactivée par défaut** (aucun seuil) : IMAP ne sait pas la montrer, et les écrans ne
viennent qu'au lot 13. L'activer avant eux cache des messages à leur titulaire.

**Retenue.** L'étape de la remise décide par compte, avant Sieve : aucun script n'est exécuté pour
un message retenu, donc ni `fileinto`, ni redirection, ni réponse d'absence. Le contenu est écrit
et chiffré comme celui d'un message, puis `fn::mail_delivery_commit` inscrit, dans une seule
transaction, la fiche `mail_quarantine` et la fiche d'idempotence de la remise. La cible
`quarantine` est seule dans son élément. Le serveur expéditeur reçoit `250`.

| Cas | Suite |
| :--- | :--- |
| Panne entre l'écriture du contenu et l'inscription | `451` : le serveur expéditeur recommence ; le contenu abandonné est purgé |
| Même message remis deux fois | une seule fiche (clé de remise) |
| Quota | la place est comptée comme celle d'un message ; compte plein : `452` dès `RCPT TO` |
| Politique DMARC `quarantine` | sous le seuil de quarantaine : « Junk », comme avant ; au-delà : retenu, raison `dmarc` |
| Score au-delà de `spam_reject_score` | refus `550`, sinon retenu hors des boîtes si `spam_quarantine_score` est réglé et atteint, « Junk » sans lui |
| Alias | copie de chaque compte jugée pour lui ; transfert vers l'extérieur sauté, comme pour « Junk » |
| Adresse de retour, dépôt du titulaire, copie, déplacement | jamais retenu |
| Expéditeur bloqué | ce seul fait ne retient pas : « Junk » (décision J59) |

**Raison** donnée au titulaire, la première qui s'applique : `dmarc`, `attachment` (extension
dangereuse, double extension ou nom de fichier trompeur), `score`.

**Droits.** Le titulaire seul lit, libère et retire (`fn::mail_can`, action `mailbox`) ; pour tout
autre, la fiche n'existe pas (`MAIL_QUARANTINE_NOT_FOUND`). L'administrateur (`mail.domain.manage`)
ne voit que des nombres : messages retenus et date du plus ancien, par compte.

| Fonction | Effet |
| :--- | :--- |
| `fn::mail_quarantine_list` | page du plus récent au plus ancien : date, expéditeur, sujet, score, raison, échéance |
| `fn::mail_quarantine_release` | inscrit le message dans la boîte de réception par le même chemin qu'une remise (non lu, date d'origine, fil, événement `mail.message.received`), une seule fois ; échantillon sain sauf `learn: false` ; ensuite `MAIL_QUARANTINE_RELEASED` |
| `fn::mail_quarantine_delete` | retire la fiche ; contenu purgé par la maintenance |
| `fn::mail_quarantine_summary` | nombres par compte, pour l'administrateur |

La libération ne recontrôle pas le quota : la place était déjà comptée. Le message libéré garde son
en-tête `X-Spam-Status: Yes`, écrit à la réception, et le verdict `quarantine` dans
`reception.spam`. La fiche libérée reste, vidée, jusqu'à son échéance.

**Durée.** `spam_quarantine_retention_days` (30 jours) depuis la mise en quarantaine, puis
`fn::mail_delivery_purge` retire la fiche et libère le contenu. La suppression d'un compte ou d'une
organisation emporte sa quarantaine.

**Événement** `mail.spam.quarantined` : organisation, compte, fiche, raison, date ; ni expéditeur,
ni sujet, ni score. **Mesures** : `quarantined.score`, `quarantined.attachment`,
`quarantined.dmarc`. Les libérations ne sont pas comptées par le nœud : aucune route de l'hôte ne
les porte avant le lot 13.

**Rust** : `DeliveryTarget::quarantine`, `DeliveryOutcome::Quarantined`, types `Quarantine*`
(`Debug` masqué), enveloppes `MailStore::quarantine_*`.

**Essais** : `tests/it/quarantine.rs` (session SMTP réelle, route locale, panne d'inscription,
suppression, adresse de retour, journal capturé sans donnée personnelle), bancs `antispam` et
`reception`.

## Lot 11 : conformité et mesures (sous-lot 11f)

**Corpus public de SpamAssassin** (2002 à 2005, 6 046 messages lus, 4 150 sains), récupéré par
`scripts/sources/fetch_sources.sh --spam-corpus`, jamais versé dans le dépôt ; essai ignoré
`tests/spam_corpus.rs` de `lyxal_mail_proto`. Seuil « Junk » de 5,0. Aucun DNS : toute existence
demandée est tenue pour vraie, aucune liste. Le corpus ne dit pas ce que donneraient SPF, DKIM et
DMARC : chaque message est jugé sans aucune authentification, puis avec les trois réussies, **y
compris pour les indésirables**. Classifieur appris sur une moitié, éprouvé sur l'autre
(2 075 sains, 948 indésirables).

| Jugement | Sains en « Junk », sans authentification | Indésirables reconnus | Sains en « Junk », tout authentifié | Indésirables reconnus |
| :--- | :--- | :--- | :--- | :--- |
| Règles seules (tout le corpus) | 2 112 sur 4 150 (51 %) | 1 508 sur 1 896 (80 %) | 157 sur 4 150 (3,8 %) | 704 sur 1 896 (37 %) |
| Règles et classifieur (seconde moitié) | 18 sur 2 075 (0,87 %) | 887 sur 948 (94 %) | 10 sur 2 075 (0,48 %) | 711 sur 948 (75 %) |

L'objectif du plan, moins de 0,1 % de sains en « Junk », **n'est pas tenu**. Avec le classifieur,
le courrier ordinaire (`easy_ham`, `easy_ham_2`) s'en approche : 1 sur 1 950 sans
authentification, 0 sur 1 950 avec ; presque toutes les erreurs viennent de `hard_ham`, des
lettres commerciales légitimes (17 puis 10 sur 125).
Avant l'apprentissage, un expéditeur sans SPF, DKIM ni DMARC a plus d'une chance sur deux d'aller
en « Junk » dans ce corpus. Ces chiffres surestiment l'erreur attendue sur du courrier
d'aujourd'hui, sans qu'on sache de combien : en-têtes réécrits à la constitution du corpus
(`FORGED_RCVD_TRAIL`, `FORGED_RECIPIENTS`), messages sans `MIME-Version`, aucune authentification à
l'époque. Le taux réel se mesurera sur le domaine d'essai (lot 22) ; d'ici là, garder le refus et la
quarantaine désactivés.

Non faits : corpus **TREC 2007** (son usage demande d'accepter un accord, ce que seule une personne
peut faire) ; **listes DNS simulées** (leur réponse serait écrite d'après le classement du corpus :
la mesure ne dirait rien) ; **comparaison avec Stalwart 1.1.1** (`tools/spam_oracle/`, voir
[`ROADMAP.md`](ROADMAP.md)).

**Mesures de bout en bout** du 2026-12-25 (version optimisée, 4 cœurs partagés).

Surcoût de l'anti-spam sur la remise : session SMTP réelle, messages de 10 Kio, serveur
`surreal` 3.3.4 en mémoire et 4 connexions, trois passages alternés, sans modèle appris, sans
historique et sans délai DNS (essai ignoré `smtp_load_spam_overhead`) :

| Clients | Débit sans, avec | Perte | p95 de la fin des données au `250` | Objectif |
| :--- | :--- | :--- | :--- | :--- |
| 1 | 12,0 à 13,3 ; 10,6 à 11,8 messages/s | 9, 17 et 12 % | + 5, + 23 et + 13 ms | ≤ 15 % et + 15 ms : tenu en moyenne, dépassé à un passage |
| 8 | 49 à 55 ; 45 à 48 messages/s | 12, 15 et 7 % | + 23, + 22 et + 29 ms | débit tenu ; latence **non tenue** |

L'analyse coûte 0,7 ms, les règles 0,1 ms ; presque tout le surcoût est `fn::mail_spam_prepare`
(8 à 9 ms pour un client, 17 à 18 ms pour huit).

| Autre mesure | Résultat | Objectif |
| :--- | :--- | :--- |
| Déplacement d'un message vers « Junk », sans puis avec apprentissage (base embarquée) | médiane 52 à 55 ms puis 63 à 65 ms ; p95 58 à 73 ms puis 71 à 95 ms | écart p95 ≤ 5 ms : **non tenu** (+ 13 à + 23 ms) |
| Déplacement de 1 000 messages, en deux appels | 34 s puis 45 à 47 s | ≤ 20 % de plus : **non tenu** (+ 33 à + 39 %) |
| Lot d'apprentissage de 200 messages de 10 Kio | 8,1 s | ≤ 2 s : **non tenu** (décision J55) |
| Réentraînement de 10 000 échantillons | 14,4 s | ≤ 60 s : tenu |

Non mesurés : questions DNS sur un vrai résolveur (les essais emploient un faux), surcoût avec un
modèle appris et un historique, p95 propre du classifieur.

## État actuel : filtres Sieve, socle SurrealQL (sous-lot 10b du lot 10)

Lot 10 (Sieve, ManageSieve, réponse d'absence) réalisé ; décisions et bilan : § « Lot 10 :
décisions du CTO et bilan ». Le sous-lot 10b pose les données et les règles en SurrealQL ;
l'interprète est dans `lyxal_mail_proto` (10a), l'exécution à la remise est décrite à la section
suivante (10c), ManageSieve au § « État actuel : `lyxal_mail::managesieve` » (10d).

**Tables.** `mail_sieve_script` (`schema/21`) : script d'un compte, d'identifiant
`mail_sieve_script:s<UUID v7>`, titulaire recopié du compte (`owner`), nom (1 à 128 caractères,
clé `name_key` sans la casse, unique par compte), texte (`content`) et taille en octets, version
(1, puis + 1 à chaque réécriture), résumé de la compilation par Rust (`summary` : `requires`,
`redirect`, `redirect_dynamic`, `vacation`, `reject`, `editheader`, `include`), actif (un seul
par compte : index unique sur `active_account`), date d'activation, script qui ne compile plus
(`broken { version, at }`). Lecture : titulaire avec `mail.mailbox.access` et compte de service
(règle de lecture par fiche) ; l'administrateur du courrier (`mail.domain.manage`) ne lit que les
scripts **actifs qui redirigent** de son organisation, et jamais leur nom ni leur texte (droits
par champ ; décision M11, question Q2). Écriture : titulaire (`fn::mail_can`, action `sieve`) ;
le compte de service ne note que `broken`, et supprime les scripts d'un compte en cours de purge
(`deleting`, `fn::mail_account_purge_step`). `mail_sieve_seen` (`schema/22`) : identifiant déjà vu
par un script (`duplicate`, réponse d'absence), `mail_sieve_seen:⟨<clé du compte>_<empreinte>⟩`,
remise qui l'a réservé (`delivery`), échéance à 31 jours au plus, compte de service seulement.
`mail_delivery` garde désormais les messages inscrits par une remise (`messages`, 0 à 8 : un par
dossier ; aucun : message écarté ou refusé) et la raison du refus d'un filtre (`rejected`).

**Réglages** (`mail_settings`, valeurs par défaut) : `sieve_max_scripts` (32 par compte, 1 à
256), `sieve_max_script_bytes` (64 Kio, 1 Kio à 1 Mio), `sieve_max_total_bytes` (1 Mio, 64 Kio à
16 Mio), `sieve_max_redirects` (3 par message, 0 à 10), `sieve_redirect_external` (redirection
hors des domaines de l'installation, **fermée** par défaut, ouverte par organisation, décision
V7), `sieve_vacation_min_seconds` (1 jour, plancher de l'installation à 1 h),
`sieve_duplicate_max_seconds` (7 jours). Les limites d'une organisation sont plafonnées par
celles de l'installation.

**Gardes** (`events/mail_guards.surql`, `fn::mail_sieve_script_refusal`,
`fn::mail_sieve_seen_refusal`) : organisation du compte, titulaire recopié, création inactive en
version 1, version qui ne fait qu'avancer (texte et résumé changés avec elle), script cassé noté
pour sa version, jamais activé (`MAIL_SIEVE_SCRIPT_INVALID`), script actif supprimé seulement avec
son compte (`MAIL_SIEVE_SCRIPT_ACTIVE`), écritures du titulaire sur un compte actif, et limites
de l'organisation (taille, nombre, volume) appliquées aussi à une écriture directe.

**Fonctions publiques** (`functions/mail_sieve.surql`) :

| Fonction | Rôle | Droit |
| :--- | :--- | :--- |
| `mail_sieve_script_list` | Scripts d'un compte sans leur texte, par nom | titulaire |
| `mail_sieve_script_get` | Script avec son texte (par identifiant, ou par nom sans la casse) | titulaire, compte de service |
| `mail_sieve_script_put` | Écrit un script compilé par Rust : créé inactif, ou texte du script de même nom remplacé (version + 1, `broken` effacé) ; version attendue (`MAIL_SIEVE_VERSION_CONFLICT`) ; limites | titulaire |
| `mail_sieve_script_space` | Place pour un script (`HAVESPACE`) | titulaire |
| `mail_sieve_script_activate` | Script actif remplacé (l'ancien désactivé d'abord), désigné par son identifiant (`script`) ou par son nom sans la casse (`name`, 1 à 128 caractères, une seule lecture sans le texte ; nom absent : `MAIL_SIEVE_SCRIPT_NOT_FOUND`) ; ni l'un ni l'autre : désactivation ; les deux : `MAIL_INVALID_PARAMETERS` | titulaire |
| `mail_sieve_script_rename` | Renommage (`MAIL_SIEVE_SCRIPT_EXISTS`) | titulaire |
| `mail_sieve_script_delete` | Suppression d'un script inactif | titulaire |
| `mail_sieve_prepare` | Texte (omis si le nœud a la version), adresses du compte puis alias qui le désignent, séparateur de sous-adresse, dossiers | compte de service |
| `mail_sieve_seen_claim` | Identifiant déjà vu, ou réservé pour la remise (lecture et écriture dans une transaction ; réservation de 15 minutes au plus, échéance posée par l'inscription) | compte de service |
| `mail_sieve_script_broken` | Script qui ne compile plus, noté pour sa version | compte de service |
| `mail_sieve_redirect_list` | Comptes de l'organisation dont le script actif redirige (compte, script, activation, cible dynamique), sans nom, texte ni adresse | `mail.domain.manage`, session système |

**Remise vers plusieurs dossiers** (décision V5). `fn::mail_recipient_resolve` rend, pour chaque
compte, son script actif et sa version (`sieve`, absent pour un script cassé).
`fn::mail_delivery_commit` reçoit pour chaque élément ses dossiers (`targets`, 0 à 8 : identifiant,
rôle SPECIAL-USE ou chemin, `create`, drapeaux, mots-clés ; `[{ special_use: inbox }]` par défaut)
et les écritures du script (`sieve` : identifiants déjà vus `seen`, raison d'un refus `rejected`) : un message par dossier (même contenu,
même fil, un `email_id` chacun ; quota compté par inscription), dossier absent créé (`create`, parents
compris ; limite de dossiers atteinte : boîte de réception, repli résolu avant le quota) ou boîte
de réception, dossier nommé deux fois (ou repli sur un dossier déjà visé) inscrit une fois (drapeaux et mots-clés réunis), mots-clés au-delà des limites écartés ;
aucun dossier : contenu et fichier libérés, fiche d'idempotence vide (raison du refus gardée),
`discarded`. Résultat d'un élément : `{ messages: [{ message, uid, mailbox }], duplicate,
discarded }`, plus `rejected` pour un message déjà remis ; `fn::mail_delivery_begin` rend
`{ duplicate, messages, rejected }` pour un message déjà remis : un message refusé par un filtre
reçoit le même refus à chaque nouvel essai, jamais une acceptation sans remise.
`mail.message.received` est publié pour chaque message inscrit. `fn::mail_delivery_purge` retire
aussi les identifiants déjà vus échus (`seen_removed`) ; la purge d'un compte retire ses
identifiants vus puis ses scripts.

**Redirection et réponse d'absence** (contrat de dépôt, compte de service seulement) : origines
`redirect` (un destinataire, expéditeur d'enveloppe permis pour le compte du script, réception
d'origine et jeton de retour exigés, avis de non-remise à l'expéditeur d'origine comme un
transfert ; hors des domaines de l'installation sans `sieve_redirect_external` :
`MAIL_SIEVE_REDIRECT_FORBIDDEN` ; comptée dans les transferts de l'organisation seulement vers
l'extérieur) et `vacation` (un destinataire, expéditeur vide, `From` permis pour le compte,
comptée dans les messages du compte) ; paramètre `account` (compte du script). Ni l'une ni l'autre
ne publie d'événement `mail.submission.*` d'état.

**Événements** (sans nom ni texte de script, ni adresse) : `mail.sieve.activated` (activation, ou
texte réécrit d'un script actif : `tenant`, `account`, `script`, `redirect`, `redirect_dynamic`,
`vacation`, `reject`, `at`) et `mail.sieve.deactivated` (`tenant`, `account`, `script`, `at`).

**Erreurs** (`error/filtres/`, thème `sieve`) : `MAIL_SIEVE_SCRIPT_NOT_FOUND`,
`MAIL_SIEVE_SCRIPT_EXISTS`, `MAIL_SIEVE_SCRIPT_ACTIVE`, `MAIL_SIEVE_SCRIPT_LIMIT`,
`MAIL_SIEVE_SCRIPT_TOO_LARGE`, `MAIL_SIEVE_SPACE_EXCEEDED`, `MAIL_SIEVE_NAME_INVALID`,
`MAIL_SIEVE_SCRIPT_INVALID`, `MAIL_SIEVE_VERSION_CONFLICT` (à réessayer),
`MAIL_SIEVE_REDIRECT_FORBIDDEN`.

**Rust.** Modèles `models/sieve.rs` et wrappers d'une ligne de `MailStore`
(`sieve_script_list`, `_get`, `_put`, `_space`, `_activate`, `_rename`, `_delete`,
`sieve_prepare`, `sieve_seen_claim`, `sieve_script_broken`, `sieve_redirect_list`) ; remise :
`DeliveryTarget`, `SpecialUse`, `DeliverySieve`, `RecipientAccount::sieve`
(`ActiveSieve`), `DeliveryOutcome::{Delivered { messages }, Discarded, Rejected { reason },
Duplicate { messages }}` (exécution des scripts : section suivante).

**Banc** : `tests/filtres.test.surql` (toutes les fonctions publiques et internes du sous-lot,
sous la session système, le compte de service, le titulaire, un autre membre, un membre sans
`mail.mailbox.access`, l'administrateur et l'administrateur d'une autre organisation ; limites
par les fonctions et par les gardes ; écritures directes refusées ; événements ; remise vers
plusieurs dossiers, doublon, message écarté ; redirection et réponse d'absence ; purge, suppression
du compte et de l'organisation).

**Mesures** (banc SurrealQL, serveur `surreal` 3.3.4 en mémoire, machine de développement
partagée, trois passages) : résolution d'un alias vers deux comptes 7 à 12 ms par appel sans script
actif, 8 à 10 ms avec (lecture du script actif par l'index `active_account` : écart dans le bruit) ;
inscription par lots de 32 : 19 à 22 ms par élément vers un dossier, 60 à 68 ms vers quatre
dossiers (dont un créé) avec un identifiant vu, 27 à 37 ms pour un message écarté (libération du
contenu et du fichier par `lyxal_storage`).

## État actuel : filtres Sieve à la réception (sous-lot 10c du lot 10)

Module `lyxal_mail::sieve` (moteur) et étape « filtres » de la chaîne de remise
(`delivery/filters.rs`), plan du lot 10 §4.4 et §4.5, décisions V3, V4, V6, V7 et V8.

**Quand.** Seulement sur le courrier **reçu** (question Q12) : port 25 et route locale entre
organisations, pour chaque compte dont la résolution rend un script actif qui compile
(`RecipientAccount::sieve`). Jamais sur un avis déposé par le serveur dans la boîte d'un
expéditeur, ni sur un message rangé par l'utilisateur. Un avis ou une réponse automatique
reçu sur l'adresse de retour `rp=` d'un dépôt authentifié est remis au compte expéditeur **à
travers ses filtres** (décision du CTO, Q12, sous-lot 10e) : `fn::mail_recipient_resolve`
(`kind: return`) rend le script actif du compte (`sieve`, absent pour un compte inactif ou un
script cassé), comme pour une adresse ordinaire ; un avis reçu pour un envoi de module, de
transfert ou d'avis n'a pas de boîte et n'est pas filtré.

**Moteur** (`SieveEngine`, un par nœud, session système de l'hôte, nom du nœud `smtp.hostname`) :
compilateur et interprète du profil Lyxal (`lyxal_mail_proto::sieve`), bornes de la section
`[sieve]` de l'hôte (`SieveSettings` : 10 000 instructions, 2 Mio d'arène réservés sur le budget
mémoire du nœud, échéance de 200 ms, 1 Mio de texte lu, variables de 4 096 octets, 3 messages
produits ; au-delà : garde implicite, comptée par motif), cache des scripts compilés par
`(script, version)` (10 000 au plus, le plus ancien retiré ; adresses du compte relues après une
minute), cache des scripts inclus, réglages des organisations gardés une minute. Un texte qui ne
compile plus est noté cassé (`fn::mail_sieve_script_broken`) et le message remis sans filtre.

**Exécution.** Le message est lu une fois pour tous ses comptes ; un message illisible par
l'interprète est remis sans filtre (compté). Pour chaque compte : réservation
(`fn::mail_delivery_begin` ; un message déjà remis ne rejoue pas le script, un message refusé
reçoit le même refus), exécution sur le fil
de la tâche (10a : p99 de 34 µs pour 100 règles), réponses aux demandes de l'interprète lues dans
la base (`include` : `fn::mail_sieve_script_get` ; dossiers : `fn::mail_sieve_prepare` ;
identifiants vus : `fn::mail_sieve_seen_claim`, qui les réserve pour la remise). L'interprète emprunte le message et son arène :
il ne traverse jamais une attente, l'exécution est **rejouée depuis le début** avec les réponses
déjà connues (16 demandes au plus, au-delà garde implicite). Actions traduites en dossiers de
remise (0 à 8 ; identifiant `:mailboxid`, puis rôle `:specialuse`, puis chemin en NFC ; valeur
illisible : boîte de réception), drapeaux et mots-clés (atomes IMAP, 100 au plus).

**Envois** (redirection, réponse d'absence), mis en file **avant l'inscription** (V4) par le
contrat de dépôt, sous une clé d'idempotence (BLAKE3 de l'empreinte de remise et du rang de
l'action) : un nouvel essai de l'expéditeur retrouve l'envoi déjà en file.

* `redirect` : origine `redirect`, expéditeur d'enveloppe = adresse du compte, `From` d'origine
  gardé, jeton de retour, réception d'origine (avis d'échec à l'expéditeur d'origine
  authentifié) ; vers l'extérieur seulement si l'organisation l'a ouvert
  (`sieve_redirect_external`, V7) ; `sieve_max_redirects` par message (Q9). Non faite (compté
  par motif) : message « Junk », message déjà passé 3 fois par ce nœud, adresse du compte
  lui-même, limite, refus de la file ; la garde implicite est alors rétablie.
* `vacation` : origine `vacation`, expéditeur vide, une réponse par correspondant et par période
  (`:days` relevé au minimum de l'organisation, `sieve_vacation_min_seconds`) ; `From` du script
  refusé pour le compte : remplacé une fois par l'adresse du compte. Non faite pour un message
  « Junk », une limite ou un refus de la file : sa copie `:fcc` est retirée et son identifiant vu
  n'est pas inscrit (sa réservation tombe au bout de 15 minutes au plus).
* Identifiants vus (`duplicate`, `vacation`) rangés sous une empreinte BLAKE3 de 32 chiffres
  (`lyxal_crypto`), jamais en clair. La demande de l'interprète est servie par
  `fn::mail_sieve_seen_claim` : lecture et réservation pour la remise dans une seule
  transaction, rejouée après un conflit ; de deux remises simultanées du même correspondant au
  même compte (un nœud ou deux), une seule voit l'identifiant non vu (une seule réponse
  d'absence, un seul message rangé par `duplicate`), un nouvel essai de la même remise le voit
  toujours non vu. Réservation de 15 minutes au plus ; échéance de la période écrite dans la
  transaction de l'inscription (16 au plus ; `duplicate` plafonné à
  `sieve_duplicate_max_seconds`).
* Garde implicite rétablie après une redirection non faite dès que le message reçu (tel quel ou
  modifié par `editheader`) n'est rangé nulle part : une copie `:fcc` de réponse d'absence ne le
  remplace pas.

**Messages produits** (en-têtes modifiés par `editheader`, copie `:fcc`) : inscrits comme des
remises à part (empreinte dérivée), avant celle du message reçu ; leurs termes d'index sont
calculés à nouveau depuis le message produit, à son inscription (le worker reprend un échec).

**Refus** (`reject`, `ereject` ; question Q3, décision V8). Port 25 : **tous** les comptes de la
transaction refusent, sans adresse de retour ni transfert → `550 5.7.1 <raison>` (ASCII
imprimable, 200 caractères), rien d'inscrit. Sinon la transaction est acceptée et, pour chaque
compte qui refuse, un avis de non-remise (`5.7.1`, en-têtes du message joints, origine `dsn`) est
mis en file vers l'expéditeur **seulement s'il est authentifié** (SPF `pass` sur `MAIL FROM`, ou
DKIM de son domaine), rien sinon (rétrodiffusion évitée, compté). **Écart assumé à la RFC 5429**
(qui demande un MDN) : avis au format des autres avis du serveur, et silence pour un expéditeur
non authentifié. Route locale entre organisations : échec définitif `550 5.7.1` du destinataire
dont tous les comptes refusent ; l'avis suit alors la règle des envois de l'installation. La
raison du refus est gardée avec la fiche d'idempotence de la remise (`mail_delivery.rejected`,
7 jours) : un nouvel essai de l'expéditeur reçoit le même `550` si tous refusent, et, après un
refus temporaire de la transaction (par exemple pendant la mise en file de l'avis), l'avis est
repris sous sa clé d'idempotence (BLAKE3 de l'empreinte de remise ; envoi gardé 14 jours) : mis
en file s'il ne l'avait pas été, jamais deux fois.

**Mesures** (`sieve_*`, aucune adresse ni nom de script ; exportées avec la réception SMTP de
l'hôte, `mail.smtp.sieve_*` de `/metrics`) : exécutions, instructions, durée cumulée et plus
longue (demandes à la base comprises), erreurs par motif (`instructions`, `memory`, `deadline`,
`include`, `script`, `other`), scripts cassés, messages illisibles, cache (succès, échecs,
scripts gardés), demandes servies, identifiants vus non notés, redirections et réponses
d'absence faites ou sautées par motif (`limit`, `forbidden`, `junk`, `period`, `loop`), copies
`:fcc`, messages modifiés, abandons, refus par issue (`smtp`, `local`, `notice`, `suppressed`) ;
refus de transaction `messages_refused.sieve`.

Envois des scripts (réponse d'absence, redirection, avis de refus) : mise en file rejouée en
entier jusqu'à 6 fois après un conflit de transaction qui dure (remises simultanées au même compte,
compteurs d'envoi partagés) ; la clé d'idempotence rend le rejeu sûr.

Mesures du 3 décembre 2026 (`tests/it/sieve.rs`, `measures_delivery_with_and_without_a_script`,
`--release --ignored`), base embarquée `mem://`, machine de développement à 4 cœurs ; chaîne de
remise entière (sans antivirus ni anti-spam) vers un compte, 200 remises successives puis 200
autres 8 à la fois sur le même compte :

| Cas | p50 | p95 | p99 | Débit (8 à la fois) |
| :--- | ---: | ---: | ---: | ---: |
| Sans script | 78,4 ms | 95,0 ms | 99,9 ms | 15 remises/s |
| Script de 20 règles (`fileinto`, `imap4flags`) | 77,0 ms | 97,0 ms | 105,2 ms | 17 remises/s |
| Réponse d'absence (un correspondant neuf par message) | 148,5 ms | 177,0 ms | 186,6 ms | 6 remises/s |

Exécution d'un script : 2,6 ms en moyenne (demandes à la base comprises), 55 ms au plus
(premier passage, cache vide). Le script de 20 règles ne coûte rien de mesurable devant
l'inscription ; une réponse d'absence double la remise (mise en file d'un envoi : trois
allers-retours et un fichier chiffré) et, 8 à la fois sur le même compte, les conflits des
compteurs d'envoi sont rejoués.

**Essais** : `tests/it/sieve.rs` (session SMTP réelle : rangement et drapeaux, abandon, garde,
nouvel essai sans nouvelle exécution ; refus `550`, avis à l'expéditeur authentifié seulement ;
même refus au nouvel essai et avis perdu repris ; deux remises simultanées : une réponse
d'absence et un message rangé par `duplicate` ; réservation d'un identifiant vu par une seule de
huit remises simultanées ; garde rétablie à côté d'une copie `:fcc` ;
redirection intérieure, extérieure fermée et vers soi-même ; réponse d'absence une fois par
période et identifiant vu sous empreinte ; en-tête ajouté ; script cassé), essais unitaires du
moteur, du plan de remise, des avis et des boucles.

## État actuel : index plein texte (sous-lots 9a, 9b et 9c du lot 9)

Plan du lot 9 validé par le CTO (décisions et bilan : « Lot 9 : décisions du CTO et bilan ») : décisions R1 à R9, dont
R1 et R2 (index plein texte de SurrealDB sur des **jetons opaques par compte**, clé de recherche
par compte scellée par la clé « fichiers » de l'organisation), R4 (indexation hors de la
transaction de remise, worker et repli borné) et R7 (contrôle allégé des lots du worker). Le
sous-lot 9a a posé le socle SurrealQL ; le sous-lot 9b calcule les jetons en Rust (termes de
`lyxal_mail_proto::text`, HMAC-SHA256 de `champ ‖ 0x00 ‖ terme` sous la clé du compte tronqué à
80 bits, base32 en minuscules : 16 caractères), indexe à la remise, au dépôt et par un worker, et
sert la recherche d'IMAP par l'index (ci-dessous, « Jetons, indexation et recherche ») ; le texte
des pièces jointes vient au 9c. Aucun mot lisible n'est rangé dans la base : le corps, les pièces
jointes et le texte cherché n'y arrivent jamais en clair.

**Table `mail_search_doc`** (`schema/20_mail_search_doc.surql`) : une fiche par contenu,
`mail_search_doc:⟨<clé du contenu>⟩`, créée par l'événement du contenu dans la transaction qui le
crée (`fn::mail_content_begin`, `fn::mail_delivery_begin`, toute autre création), retirée avec lui
(`REFERENCE ON DELETE CASCADE`) ; une copie ou un déplacement ne crée aucune fiche.

| Champ | Contenu |
| :--- | :--- |
| `tenant`, `account`, `owner`, `content`, `protection`, `size` | Recopiés du contenu et du compte (garde), immuables |
| `file` | Fichier du contenu tant qu'il est stocké (recopié par l'événement du contenu ; `NONE` avant l'écriture et après la libération) : le worker réserve sans lire les fiches des contenus |
| `messages` | Messages qui lisent le contenu (copies), tenus par l'événement des messages : un jeton trouvé devient un UID du dossier par leur clé (`<clé du dossier>_<10^10 + UID>`), sans `IN` |
| `state` | `pending` (à indexer), `indexed` (jetons de la version `version`), `failed` (trois essais en échec), `skipped` (contenu protégé pour l'utilisateur, `openpgp` ou `client` : jamais indexé) |
| `version`, `terms` | Version du découpage (0 : jamais indexé ; ne recule jamais, `MAIL_SEARCH_VERSION_STALE`) ; jetons séparés par une espace (4 Mio au plus) |
| `truncated`, `extracted` | Texte tronqué (1 Mio par message) ; pièces jointes lues, non lues, illisibles |
| `attempts`, `failure`, `claim`, `lease_until`, `indexed_at` | Réservation sous bail par le worker, essais, raison du dernier échec (mot court), délai de reprise |

Analyseur `mail_search_opaque` (`TOKENIZERS blank`, aucun filtre) ; index `mail_search_terms`
(`FULLTEXT … BM25`, table créée vide), `(state, version)` (worker) et `(account, state, version)`
(contenus pas encore indexés d'un compte). Lecture par la règle allégée commune aux messages
(titulaire dans son organisation, compte de service) : un autre membre, l'administrateur et
l'exploitation de l'installation n'en lisent aucune ; aucune création ni suppression directe ;
mise à jour par le compte de service seul, contrôlée fiche par fiche par la règle allégée réduite
au compte de service (les fonctions contrôlent `fn::mail_can` une fois par appel). Garde
(`fn::mail_write_refusal`) : fiche créée vide et cohérente avec son contenu, version qui ne
recule pas, `skipped` si et seulement si le contenu n'est pas `platform`, `indexed` avec une
version, retrait seulement avec le contenu ou le compte. Aucun compteur tenu sur le compte : l'état
de l'index se compte à la demande (`fn::mail_search_status`).

**Vérification exigée par le plan (§3.6.4) : une mise à jour de la seule liste `messages` ne fait
pas recalculer l'index des jetons.** Mesurée sur le binaire 3.3.4 (banc
`scripts/bench/mailbox/bench_mail_module.py --fulltext-body`, temps d'exécution annoncé par le
serveur, RocksDB, boîte de 100 000 messages) : `messages +=` coûte 3,3 ms (médiane) sur une fiche
indexée de 250 jetons, 3,0 ms sur une fiche sans jetons, contre 7,9 ms pour une réécriture des
jetons ; même constat en mémoire (2,4 ms, 2,4 ms, 4,7 ms) et sur une table nue (0,87 ms avec
l'index, 0,75 ms sans, 32 ms pour une réécriture de 3 000 jetons). La liste reste donc sur
`mail_search_doc` ; le repli prévu (table voisine `mail_search_ref`) n'est pas utilisé.

**Mesures** (`bench_mail_module.py --messages 100000 --fulltext-only --engine rocksdb`, 1er
décembre 2026, machine virtuelle de 4 cœurs, binaire 3.3.4 sur RocksDB ; corpus synthétique de
250 mots par message tirés de 40 000 selon une loi de Zipf, soit environ 230 jetons distincts ;
boîte de 100 000 messages de jean, 10 000 de marie ; temps vus par le client, médiane / 95e
centile sur 3 répétitions, recherche de tout le dossier) :

| Mesure | Résultat |
| :--- | :--- |
| Écriture des jetons au chargement (lots de 32, session système) | 4,7 ms par message (134 / 225 ms par lot) |
| Écriture des jetons d'un message (compte de service) | 17,6 / 23,6 ms |
| Copie d'un message (membre ; document du contenu tenu par la garde) | 26 / 43 ms |
| Mot rare (51 trouvés), membre | 32 / 34 ms (objectif 200 ms : tenu) |
| Mot moyen (1 998 trouvés), membre | 218 / 256 ms |
| Deux mots (moyen et rare), membre | 183 / 204 ms |
| **Mot fréquent (50 006 trouvés, la moitié de la boîte), membre** | **6,6 / 6,7 s** (objectif 2 s : **non tenu**) ; session système : 1,8 / 1,9 s |
| Mot fréquent et `\Seen` (parcours par fenêtres, 3 appels), membre | 17,9 / 18,3 s |
| `NOT` mot rare (parcours par fenêtres, 3 appels), membre | 6,1 / 6,3 s |
| Petit compte (10 000 messages) : mot fréquent (4 980) ; mot rare | 416 / 543 ms ; 21 / 23 ms |
| Mot rare avec 1 000 contenus pas encore indexés | 93 / 94 ms (1 051 rendus, dont les 1 000 à vérifier) |
| Réindexation (lots de 10 000, compte de service) | 18,5 s par lot (1,9 ms par document) |
| État d'un compte de 100 209 documents (`fn::mail_search_status`, membre) | 4,7 / 5,7 s |
| Réservation par le worker sur un arriéré de 100 209 documents : 32 ; 500 | 107 / 116 ms ; 878 / 949 ms |
| Place sur disque : après le chargement ; après les mesures ; après l'arrêt ; après redémarrage et 120 s de repos | 4 611 ; 4 996 ; 674 ; 674 Mio |

Ce que les mesures du sous-lot 9a montraient : un mot rare ou moyen et un petit compte sont
servis vite, et le coût d'un compte ne dépend pas des autres (partition par jetons) ; un mot
présent dans la moitié d'une grande boîte coûtait 6,6 s sous la session d'un membre, dont environ
4,8 s pour la règle de lecture des 50 000 documents. La place après l'arrêt (674 Mio pour 110 000
messages de 250 mots, enveloppes et index compris) est celle que RocksDB garde une fois ses
journaux vidés : SurrealDB 3.3.4 n'offre pas de compactage à la demande. L'état d'un compte
compté à la demande coûte 4,7 s pour 100 000 documents.

**Mesures du sous-lot 9b** (même banc, recherche comme la session IMAP : contrôle du titulaire au
nom du membre, ensembles lus une fois sous la session système et gardés, fenêtres de
`fn::mail_message_search` avec la part des ensembles ; machine partagée avec d'autres
compilations) :

| Mesure | 9a (lecture au nom du membre) | 9b (contrôle du membre, lecture sous la session système, ensembles gardés) |
| :--- | -: | -: |
| **Mot fréquent (50 003 trouvés, la moitié de la boîte)** | 6,6 / 6,7 s | **4,3 / 7,1 s** ; lecture de l'index seule, cache chaud : 1,8 à 1,9 s (objectif 2 s : **non tenu**, à 0,1 s près à chaud) |
| Mot fréquent et `\Seen` (3 fenêtres de 50 000) | 17,9 / 18,3 s | 10,2 / 10,2 s (ensembles lus une fois : 1,9 s ; 3 fenêtres : 8,3 s) |
| Mot fréquent et non `\Seen` (3 fenêtres) | — | 9,5 / 9,7 s |
| `NOT` mot rare (3 fenêtres) | 6,1 / 6,3 s | 6,1 / 6,4 s |
| Mot moyen (2 000 trouvés) | 218 / 256 ms | 176 / 188 ms |
| Mot rare (51 trouvés) | 32 / 34 ms | 71 / 79 ms (objectif 200 ms : tenu ; deux appels au lieu d'un) |
| Deux mots (moyen et rare) | 183 / 204 ms | 120 / 153 ms |
| Petit compte : mot fréquent (4 980) ; mot rare | 416 / 543 ms ; 21 / 23 ms | 247 / 428 ms ; 50 / 54 ms |
| Mot rare avec 1 000 contenus pas encore indexés | 93 / 94 ms | 85 / 128 ms (1 000 rendus à vérifier par la session) |
| Contrôle du titulaire (`fn::mail_mailbox_scope`) | — | 9 à 27 ms |
| Écriture des jetons au chargement (lots de 32) ; d'un message (compte de service) | 4,7 ms par message ; 17,6 / 23,6 ms | 5,3 ms par message ; 24,6 / 75 ms (machine chargée) |
| Réservation de 32 ; de 500 (arriéré de 100 209) | 107 / 116 ms ; 878 / 949 ms | 99 / 117 ms ; 895 / 938 ms |
| Place sur disque après redémarrage et 60 s de repos | 674 Mio | 673 Mio |

Le mot fréquent reste au-dessus de l'objectif de 2 s (1,8 à 1,9 s à chaud pour la seule lecture
de l'index, 7 s à froid) ; combiné à un drapeau, le parcours de 100 000 messages par fenêtres
(environ 2,7 s par fenêtre de 50 000) domine.

**Clé de recherche** (`mail_account.search_key`, objet `{ sealed, key_id, created_at }`) :
enveloppe `enc:v2` d'une clé HMAC de 32 octets, scellée par la clé « fichiers » de
l'organisation (`lyxal_secrets`, extension `HmacKey::seal` / `open` et
`FileKeys::seal_hmac_key` / `open_hmac_key` du sous-lot 9b, décision Q1), lisible par le titulaire,
inutilisable sans la clé maîtresse de l'hôte. Posée une fois par le compte de service ; jamais
retirée ni remplacée par une autre (garde : `MAIL_SEARCH_KEY_EXISTS`) ; seul un rescellement
(même `created_at`) change l'enveloppe et la clé qui la scelle.

| Fonction | Droit | Paramètres → résultat |
| :--- | :--- | :--- |
| `mail_search_key_get` | titulaire, compte de service | `{ account }` → `{ sealed, key_id, created_at }` ; `MAIL_SEARCH_KEY_NOT_FOUND` si aucune |
| `mail_search_key_set` | compte de service | `{ account, sealed (enc:v2), key_id (celle que nomme l'enveloppe) }` → `{ sealed, key_id, created_at, created }` : posée si absente ; déjà posée (deux nœuds) : la première, `created` faux |
| `mail_key_reseal_list` | compte de service | `{ tenant, key_id, retired_at, after, limit }` → `{ accounts: [{ id, sealed }], model, waiting }` : enveloppes scellées par une clé « fichiers » retirée |
| `mail_key_reseal` | compte de service | `{ tenant, account (absent : anti-spam), expected_key_id, sealed, key_id }` → `{ resealed }` : enveloppe rescellée rangée, clé HMAC inchangée |
| `mail_search_index_write` | compte de service | `{ items : 1 à 32 × { content, version, terms (1 jeton au moins), truncated, extracted }, claim }` → `{ written, skipped : [{ content, code }] }` (`MAIL_CONTENT_NOT_FOUND`, `MAIL_CONTENT_STATE_INVALID` pour un contenu non `platform`, `MAIL_SEARCH_VERSION_STALE`, `MAIL_SEARCH_INDEX_BUSY` : réservé par un autre, bail en cours) ; contrôle par `fn::validation_checks_report` (R7) |
| `mail_search_pending` | compte de service | `{ version, limit (32 ; 1 à 500), lease_seconds (300) }` → `{ claim, locked_until, items : [{ content, tenant, account, file, size, protection, attempts }] }` : documents `pending` d'une version au plus égale, libres, dont le contenu est stocké ; réservés en une écriture ; trois réservations sans écriture ni échec noté : `failed` |
| `mail_search_failed` | compte de service | `{ items : [{ content, reason }], claim }` → `{ marked, skipped }` : repris après 5 minutes par essai, `failed` au troisième |
| `mail_search_reindex` | compte de service, session système | `{ below_version, account, limit (1 000) }` → `{ marked, next }` : documents indexés ou en échec d'une version plus basse remis à `pending` (jetons gardés jusqu'à la nouvelle écriture) |
| `mail_search_status` | titulaire, compte de service | `{ account }` → `{ indexed, pending, failed, skipped }`, comptés à la demande par l'index `(account, state, version)` |
| `mail_mailbox_scope` (`functions/mail_mailbox.surql`) | titulaire, compte de service | `{ mailbox }` → `{ mailbox, account, tenant, uid_next }` : le **seul** contrôle `fn::mail_can` d'une recherche dans l'index ou d'une lecture des clés (`fn::mail_message_keys`), au nom de l'utilisateur, fait avant toute lecture sous la session système (dossier invisible : `MAIL_MAILBOX_NOT_FOUND` ; autre identité : `MAIL_PERMISSION_DENIED`) |
| `mail_search_text_resolve` | session système de l'hôte seulement | `{ mailbox, account (rendu par mail_mailbox_scope), leaves : 1 à 32 × { terms : 1 à 32 groupes de 1 à 16 jetons }, text_version, uid_min, uid_max }` → `{ found : UID croissants trouvés par chaque feuille, unindexed : UID dont le contenu n'est pas indexé à cette version }` ; dossier d'un autre compte : `MAIL_MAILBOX_NOT_FOUND` ; `MAIL_SEARCH_LIMIT` au-delà de 500 000 documents trouvés par un groupe ou de 50 000 documents du compte pas encore indexés ; toute autre identité (titulaire et compte de service compris) : `MAIL_PERMISSION_DENIED` |

**Feuille `text` de `fn::mail_message_search`** (réécrite en place au sous-lot 9b, décisions du
CTO après 9a) : `{ op: "text", set }`, l'ensemble de rang `set` (0 à 31) du paramètre `texts`
(`{ found : un ensemble d'UID par feuille, unindexed : UID dont le contenu n'est pas indexé }`,
50 000 UID au plus par ensemble), exigé avec une feuille `text`. La session calcule ces ensembles
**une fois** par recherche — contrôle du titulaire par `fn::mail_mailbox_scope`, puis lecture de
l'index sous la session système par `fn::mail_search_text_resolve` (index plein texte seul dans
la requête, compte, état et version filtrés sur les trouvés, un groupe après l'autre ; listes
`messages` ramenées aux UID du dossier par une plage d'identifiants) — et passe à chaque fenêtre
la part qui la concerne ; la fonction ne garde que celle de sa fenêtre. Un contenu **pas encore
indexé** (`pending`, `failed`, autre version) n'est ni trouvé ni écarté : sa feuille vaut vrai sous
un nombre pair de `not`, faux sous un nombre impair, et ses UID retenus sont rendus dans
`unindexed` (sous-ensemble de `uids`), que la session vérifie : jamais un résultat faux pendant un
rattrapage. Programme fait des seules feuilles `text` de la conjonction de tête : rendu sans lire
les messages (la session IMAP le calcule elle-même sans appel) ; feuille `text` dans la
conjonction de tête avec d'autres critères : candidats lus par leurs identifiants s'ils sont au
plus `limit` et au plus un UID sur quatre de la plage (une lecture par identifiant coûte environ
quatre fois une lecture par plage), sinon parcours par fenêtres. Un contenu `skipped` n'est
cherché que par ses métadonnées.

**Sens des critères avec l'index (décisions R3, Q2, Q3)**, servi par la session IMAP : `BODY`, `TEXT` et `HEADER` trouvent un message qui contient **tous les mots** cherchés (ou
leur racine), dans n'importe quel ordre ; `SUBJECT`, `FROM`, `TO`, `CC`, `BCC` trouvent un message
dont chaque mot cherché **commence** un mot du champ (préfixes sur le sujet et les adresses
seulement). La sous-chaîne exacte de la RFC 9051 §6.4.4 n'est plus garantie (comme Stalwart et
Dovecot avec index).

**Ce que voit qui lit la base sans la clé maîtresse** (plan §3.7) : en plus des enveloppes, sujets,
adresses, dates et tailles (M8), un ensemble de jetons opaques par message, stables dans un
compte : quels messages d'un même compte partagent des mots et la fréquence de chaque jeton
(analyse de fréquence possible sur les mots courants) ; aucun mot du corps ni des pièces jointes,
aucune position, rien de comparable d'un compte à l'autre.

Fonctions internes : `fn::mail_search_contents`, `fn::mail_search_unindexed`,
`fn::mail_search_uids`, `fn::mail_search_text_sets`, `fn::mail_search_text_candidates`,
`fn::mail_search_item_check`, `fn::mail_search_batch_report`, `fn::mail_search_doc_refusal`.
Banc : `tests/recherche.test.surql` (42 essais : document créé avec chaque contenu, `skipped`,
règle de lecture, clé posée une fois et jamais remplacée, écriture des jetons et refus, bail et
jeton, échecs, réindexation, état du compte, feuille `text` seule et combinée, `not`, `or`, plages
d'UID, contenus pas encore indexés, autre version, copie et déplacement, droits de chaque
identité, gardes, écritures filtrées).

Choix faits au sous-lot 9a, hors du texte du plan :

* `fn::mail_search_reindex` est réservée au compte de service et à la session système (hôte qui
  démarre avec une version plus haute, sous le bail d'installation, plan §3.6.6) : l'exploitation
  de l'installation (`mail.installation.manage`), que le plan nommait aussi, ne lit pas les
  documents de l'index (règle allégée commune aux messages) ; l'élargir aurait ouvert la lecture
  des listes de messages de tous les comptes.
* `fn::mail_search_key_get` rend `MAIL_SEARCH_KEY_NOT_FOUND` quand le compte n'a pas de clé (le
  tableau du plan disait `NONE`, son tableau des codes ce code) ; `fn::mail_search_key_set` rend la
  clé déjà posée avec `created` faux, et `MAIL_SEARCH_KEY_EXISTS` est levé par la garde.
* `fn::mail_search_index_write` exige au moins un jeton (le Core refuse une chaîne vide ; tout
  message porte au moins les noms de ses en-têtes) et rend les éléments écartés avec leur code ;
  `MAIL_CONTENT_STATE_INVALID` nomme un contenu non `platform`.
* Le résultat de `fn::mail_message_search` porte toujours `unindexed` (vide sans feuille
  `text`), rupture coordonnée avec `MessageSearchPage` (Rust).
* `file` et `size` recopiés sur le document, réservation en une écriture, et mise à jour
  contrôlée par la règle allégée du compte de service : la lecture des fiches des contenus (leur
  permission évalue `fn::mail_can`, environ 2,7 ms par fiche sous le compte de service), la
  permission de mise à jour en `fn::mail_can` (environ 1,6 ms par fiche) et une recherche par
  fermeture faisaient durer 3,3 s une réservation de 500 documents (0,7 s après ; banc de 2 000
  messages en mémoire).
* **Aucun compteur des documents par état tenu sur le compte** (le plan les voulait tenus par les
  gardes) : la création d'un document dans la transaction de `fn::mail_delivery_begin` faisait
  écrire la fiche du compte par des réservations de remise parallèles, et deux essais de
  `tests/it/reception.rs` (remises simultanées dans un compte et dans une organisation) ont
  échoué par conflits de transaction ; les écritures des jetons (9b) se seraient aussi heurtées aux
  remises. `fn::mail_search_status` compte donc à la demande par l'index `(account, state,
  version)`, au nom de l'appelant : le titulaire et le compte de service seulement (l'administrateur
  ne lit pas les documents de l'index).

### Jetons, indexation et recherche (Rust, sous-lot 9b)

**Termes** (`lyxal_mail_proto::text`, README de ce crate) : mots Unicode (bigrammes pour le
chinois, le japonais et le coréen), forme NFKD sans accents en minuscules, langue détectée par
message (`whatlang`, sinon la première langue de `[search]`), racines Snowball (`~racine`),
préfixes du sujet et des adresses ; champs `s`, `f`, `t`, `c`, `k`, `b`, `a` (pièces jointes,
ci-dessous), `h` (`nom:mot`), `n` (noms d'en-têtes), `x` ; 1 Mio de texte et 200 000 termes par
message au plus (`truncated`) ; version du découpage `TEXT_VERSION` = 2 depuis le sous-lot 9c.

**Pièces jointes** (sous-lot 9c, `lyxal_mail_proto::extract` et `text::attachments`, README de
ce crate) : chaque pièce jointe donne au champ `a` les mots de son nom de fichier, puis le texte
d'une partie texte ou HTML, d'un document PDF non chiffré, Office Open XML, OpenDocument, EPUB ou
RTF, et le sujet, le corps et les pièces d'un message joint ; `BODY` les trouve (champs `b` et
`a`), `TEXT` aussi (`x`). Lues après le corps, dans le même budget de 1 Mio, sous les bornes de
`[search]` de l'hôte : 64 pièces lues par message, 64 Mio par document, 64 Mio décompressés par
partie, 256 Mio décompressés pour tout le message, **3 s** depuis le début du découpage (sous le
délai de 5 s : un document trop lent est coupé, le corps reste indexé, le message est noté
`truncated`). Comptes rangés avec les jetons (`extracted { read, unread, unreadable }` de
`mail_search_doc`) et mesures du nœud (`search_attachments_read`, `_unread`, `_unreadable`,
`search_pdf_encrypted`). **PDF chiffrés non lus** (question Q5 : le déchiffrement n'est pas
porté hors de `lyxal_crypto`) : seul leur nom est indexé, ils sont comptés. Le découpage se fait
toujours hors de la boucle asynchrone : à la remise et par le worker (délai de 5 s), et pour les
contenus pas encore indexés lus par la session IMAP (`search::message_terms`).

**Réindexation** (plan §3.6.6) : au repos, le worker remet à indexer les contenus rangés par une
version plus basse du découpage (`fn::mail_search_reindex`, 1 000 par appel tant qu'il en trouve,
puis un contrôle toutes les 10 minutes ; mesure `search_reindexed`). Jusqu'à leur nouvelle
écriture, la recherche les tient pour pas encore indexés (vérifiés par la session, dans ses
bornes ; au-delà de 50 000 contenus pas encore indexés dans un compte : `NO [LIMIT]` « Index
under construction » pendant le rattrapage).

**Clé de recherche** (`lyxal_mail::search::SearchKeys`) : à la première indexation ou recherche
d'un compte, une `HmacKey` tirée par `OsRng`, scellée par `FileKeys::seal_hmac_key` (clé
« fichiers » de l'organisation ; contexte `lyxal_mail / mail_account / <clé du compte> /
search_key`) et posée par `fn::mail_search_key_set` (deux nœuds : la première gagne, l'autre
ouvre la sienne) ; ouverte par `FileKeys::open_hmac_key` (cache des clés « fichiers » compris) ;
gardée ouverte 60 s, 1 024 comptes au plus par nœud, effacée à l'éviction ; jamais journalisée.

**Indexation** (`SearchIndex`, session système de l'hôte) : l'étape **index** de la chaîne de
remise calcule les termes une fois par message (hors de la boucle asynchrone, délai de 5 s) et
les remet au dépôt de chaque compte ; après l'inscription, hors de sa transaction (R4), les
jetons du compte sont écrits par `fn::mail_search_index_write` ; le dépôt d'un titulaire
(`APPEND`) fait de même. Un échec (délai, clé, base) est compté et laisse le contenu `pending`.
Le worker `lyxal_mail:mail.search_index` (`SearchIndexWorker`, criticité `Optional`, un par nœud)
réserve les contenus `pending` par lots de 32 sous bail (`fn::mail_search_pending`), lit et
déchiffre leur fichier sous la session système (64 Mio au plus), calcule les termes, écrit les
jetons sous le jeton de réservation et note les échecs par un mot court (`storage`, `decrypt`,
`unreadable`, `empty`, `timeout`, `key`, `too_large` ; `fn::mail_search_failed`) ; il enchaîne les
lots tant qu'il en trouve, attend 5 s sinon, s'arrête au signal d'arrêt entre deux lots (une
réservation interrompue expire et est reprise). Deux nœuds ne prennent jamais le même contenu
(réservation en une écriture). Mesures (`SearchIndex::snapshot`) : `search_indexed`,
`search_failed`, `search_skipped`, `search_indexed_on_delivery`,
`search_delivery_index_failed`, `search_keys_created`, `search_index_reads`,
`search_attachments_read`, `search_attachments_unread`, `search_attachments_unreadable`,
`search_pdf_encrypted`, `search_reindexed` ; aucun texte.

**Recherche d'IMAP** (`imap::session::search`, avec l'index remis par l'hôte) : `BODY`, `TEXT`,
`HEADER` d'un autre champ et, pour un texte dont chaque mot a trois caractères au moins,
`SUBJECT`, `FROM`, `TO`, `CC`, `BCC` (et `HEADER` de ces champs) deviennent des critères de
termes ; un texte plus court reste cherché par sous-chaîne dans l'enveloppe en base ; un texte sans
aucun mot (`BODY "..."`) est contenu partout. La session contrôle **une fois** les droits du
titulaire sur le dossier (`fn::mail_mailbox_scope`, au nom de l'utilisateur) ; la lecture de
l'index (`SearchIndex::resolve` → `fn::mail_search_text_resolve`, session système) n'est offerte
qu'avec la preuve de ce contrôle (`MailboxGrant`, que seul `MailboxGrant::check` construit) ; les
ensembles trouvés sont gardés pour toutes les fenêtres (décisions du CTO après 9a). Critères de
texte seuls en conjonction : résultat calculé par la session, sans appel de plus ; sinon
parcours par fenêtres (`window` UID connus par appel, avec la part des ensembles). Les messages
dont le contenu n'est pas encore indexé et qui peuvent satisfaire la recherche sont lus
(lecture par plage du lot 8, dans `imap.search_content_max_messages` et `_bytes`), découpés en
termes et l'arbre est évalué exactement sur eux ; au-delà, `NO [LIMIT]` « Index under
construction ». Un critère que l'index ne sert pas (plus de 32 mots) fait chercher toute la
commande par la lecture bornée du lot 8 (sous-chaîne). Sans index (clé maîtresse absente,
`search.enabled = false`), la recherche reste celle du lot 8.

**Essais** : `tests/recherche.test.surql` (ensembles de l'index, feuille `text` avec ses
ensembles, contrôle du titulaire : titulaire, autre membre, administrateur, autre organisation,
compte de service ; lecture de l'index refusée à toute session d'utilisateur) ;
`tests/it/imap_index.rs` (recherche d'IMAP par l'index : mots, racines, débuts de mots, en-têtes,
`NOT`, `OR`, drapeaux, contenu pas encore indexé vérifié, rattrapage par le worker ; **un
non-titulaire est refusé avant toute lecture de l'index** et aucune session d'utilisateur ne lit
l'index elle-même ; étape index de la chaîne de remise pour deux comptes, jetons propres à chaque
compte ; deux nœuds sur un arriéré de 40 contenus, une seule clé ; aucun texte au journal) ;
`lyxal_crypto` et `lyxal_secrets` (scellement d'une clé HMAC, rotation, cache) ;
`lyxal_mail_proto::text` et `extract` (sous-lot 9c : chaque format, PDF chiffré, bombes de
décompression, imbrications profondes, boucles, entrées en trop, échéance, documents tronqués et
altérés, six cibles de fuzzing) ; `tests/it/imap_index.rs` étendu au 9c (mot d'une pièce jointe
DOCX et PDF trouvé par `BODY` par l'index et, pas encore indexé, par la session ; PDF chiffré
compté et non lu ; réindexation d'un contenu rangé par une version plus basse).

Choix faits au sous-lot 9b, hors du texte du plan :

* **Lecture de l'index et contrôle unique** (décision du CTO après 9a) : deux fonctions
  publiques nouvelles, le contrôle au nom de l'utilisateur (aujourd'hui `fn::mail_mailbox_scope`,
  commun à l'index et aux clés depuis la décision du CTO du 2026-12-03) et
  `fn::mail_search_text_resolve` (session système seulement) ; le contrôle précède la lecture par
  construction (type `MailboxGrant`), et la fonction de lecture refuse toute autre identité.
  `fn::mail_message_search` reçoit les ensembles (`texts`) au lieu des jetons et de
  `text_version` (rupture coordonnée, essais réécrits).
* **Champ `h`** : `nom:mot` (mot lié au nom de son en-tête) au lieu du seul mot, pour que
  `HEADER X-Ticket 42` ne trouve pas un `42` d'un autre en-tête ; noms d'en-têtes aussi dans `x`
  (`TEXT ticket`).
* **Langue des critères** : non détectée sur quelques mots ; racines dans les langues de
  `[search]` (4 au plus, `fr` et `en` par défaut) ; un message dont la langue n'est pas détectée
  prend la première.
* **`lyxal_mail_proto::text` écrit pour Lyxal** sur le modèle de Stalwart `nlp`, sans code
  repris (le plan prévoyait un portage) : `unicode-segmentation`, `whatlang` et `rust-stemmers`
  suffisent.
* **Contenus non indexés vérifiés par les termes** (même sens que l'index) et non par la
  sous-chaîne du lot 8.

Choix faits au sous-lot 9c, hors du texte du plan :

* **Échéance de 3 s pour les pièces jointes**, sous le délai de 5 s du découpage : un document
  lent est coupé (texte rendu jusque-là) au lieu de faire échouer tout le message (le plan
  prévoyait un délai de 5 s par message, dont l'échec aurait laissé le corps hors de l'index).
* **Noms de fichiers des pièces jointes dans `a`** (le plan les indexait pour un PDF chiffré) :
  pour toute pièce jointe.
* **Messages joints lus dans `a`** (sujet, corps, pièces), de proche en proche ; parties texte et
  HTML jointes lues sans `extract`.
* **Réindexation par le worker au repos** sur chaque nœud (appel rejouable), au lieu d'un appel
  unique sous le bail d'installation au démarrage d'un hôte : un nœud d'une version plus ancienne
  pendant une mise à jour progressive est rattrapé.
* **Corpus d'essai écrit pour Lyxal** (documents construits en mémoire) : les fichiers d'essai
  de Stalwart cités par ses mentions ne sont pas dans son dépôt au commit figé.

## État actuel : envoi (SurrealQL, sous-lot 6c du lot 6)

Décisions du CTO E2 à E7 et E14 à E32 (plan du lot 6, validé le 27 novembre 2026 et supprimé
après le lot ; son texte reste dans l'historique Git). Le worker d'envoi, le client SMTP, la
signature DKIM et le dépôt authentifié (6d, 6e), puis les avis reçus et le transfert à la
réception (6f) s'appuient sur ces fonctions.

| Table | Contenu |
| :--- | :--- |
| `mail_submission` | Envoi `mail_submission:s<UUID v7 en hexadécimal>` : origine (`submission` : dépôt authentifié ; `module` : contrat public ; `forward` : transfert ; `dsn` : avis vers l'extérieur), compte et titulaire, expéditeur, adresses des champs d'en-tête contrôlées, adresse d'enveloppe et jeton de retour (unique, lisible du compte de service seulement), référence du module appelant, contenu (fichier chiffré `queue/<clé>.eml` du bucket `lyxal-mail`), préfixe (`DKIM-Signature`, compte de service seulement), demande d'avis (`RET`, `ENVID`), réception d'origine d'un transfert (`spf`, `envelope_dkim`), états `pending` → `queued` → `done`, destinataires ouverts, abandon, fin de vie (`expire_hours`) |
| `mail_queue_recipient` | Destinataire en file `⟨<clé de l'envoi>_<10^3 + rang>⟩` : adresse, domaine, route locale, `NOTIFY`, `ORCPT`, état (`scheduled`, `running`, `delivered`, `relayed`, `failed`, `expired`, `canceled`, `bounced`), essais, échéance, bail et jeton de réservation (compte de service seulement), dernier résultat (étape, codes, texte assaini, serveur, TLS), retard, avis produits |
| `mail_queue_destination` | Suspension d'une destination injoignable (5 min doublé, 2 h au plus) et échecs consécutifs |
| `mail_dkim_key` | Fiche publique d'une clé DKIM (`rsa-sha256` 2 048 bits, `ed25519-sha256`) : sélecteur, `p=`, chemin du secret `mail/dkim/<domaine>/<sélecteur>` (compte de service seulement), `pending` → `active` ; `dns_state` : état de son enregistrement dans `lyxal_infra` |
| `mail_send_counter` | Limites d'envoi : messages et destinataires d'un compte par jour UTC, messages des modules d'une organisation par heure, transferts par jour ; pris par l'événement de création d'un envoi, rendus à l'abandon, purgés |

`mail_domain` porte `module_senders` (parties locales des modules, jamais une adresse inscrite :
`MAIL_MODULE_SENDER_CONFLICT`) et `backscatter_protection` ; `mail_settings` les limites d'envoi
(organisation plafonnée par l'installation : 100 destinataires par message, 1 000 messages et
2 000 destinataires par compte et par jour, 10 000 messages de modules par heure, 10 000
transferts par jour) et, pour l'installation seulement, `retry_intervals` (5, 10, 20, 40, 80,
120 min, le dernier répété), `retry_jitter_percent` (10), `delay_notice_hours` (4),
`expire_hours` (120).

**Contrat public de dépôt (stable, décision E19, solution B)** pour les autres modules, sans
dépendance Cargo ni de manifeste : `fn::mail_submission_begin({ origin: "module", from,
header_from, recipients: [{ address, notify, orcpt }], size, smtputf8, eight_bit, dsn,
client_reference })` → `{ submission, tenant, bucket_name, key, max_size, return_address,
expires_at }` ; écriture du fichier par `StorageService::put` (bucket chiffré `lyxal-mail` de
l'organisation, clé rendue ; l'hôte crée le bucket s'il manque) ; `fn::mail_submission_commit({
submission, object })` → `{ submission, recipients, queued_at }` ; `fn::mail_submission_abort`,
`fn::mail_submission_get` (sans texte distant pour un module), `fn::mail_submission_cancel` ;
issue par les événements `mail.submission.delivered`, `.delayed`, `.failed`, `.bounced` (un par
destinataire ; charge : `tenant`, `submission`, `recipient`, `rank`, `origin`,
`client_reference`, `status`, `attempts`, `local`, `at`, et `outcome` ; ni adresse, ni domaine,
ni texte distant ; aucun pour un avis). Appelant : session système d'un hôte, ou compte de
service `mail.relay` (qui a aussi `storage.worker` pour clore) ; expéditeur parmi les
`module_senders` d'un domaine actif ; 100 destinataires, `module_messages_per_hour`. Un module peut aussi
envoyer **au nom d'une personne** (`identity` et `tenant` ensemble) : session système ou compte de service
`mail.worker` seulement, jamais `mail.relay` ; compte actif, `mail.send` et adresses de cette personne,
ses limites du jour. `idempotency_key` est facultative pour un module : le même dépôt refait par la
même organisation, et au nom de la même personne, rend l'envoi déjà en file.

| Fonction | Rôle | Droit |
| :--- | :--- | :--- |
| `fn::mail_sender_check` | Droit d'envoyer sous des adresses (adresses du compte, sous-adresses, alias qui le nomment dans `senders`, domaines actifs de l'organisation), rangs refusés | `mail.send` |
| `fn::mail_submission_begin` | Dépôt pending : droit, expéditeur (une seule règle, `fn::mail_sender_allowed`, revérifiée par la garde), destinataires, taille, limites ; transfert ou avis : clé d'idempotence exigée, envoi déjà en file sous cette clé rendu tel quel (`queued`) | `mail.send`, `mail.relay` ou session système, `mail.worker` (transfert, avis, module au nom d'une personne) |
| `fn::mail_submission_commit` | Fichier contrôlé, destinataires mis en file (route locale posée), une transaction | compte de service, session système ; `mail.relay` pour un module |
| `fn::mail_submission_abort`, `_get`, `_cancel` | Abandon (compteurs rendus), lecture, annulation des destinataires en attente | titulaire, `mail.relay` (modules), compte de service ; jamais un administrateur |
| `fn::mail_queue_claim` | Réservation dans l'ordre des échéances, par pages bornées de l'index `due_second` : échus et baux expirés (reprise après un arrêt brutal, sans essai compté), destinations suspendues et domaines saturés écartés, jeton et bail | compte de service, session système |
| `fn::mail_queue_renew`, `_prepare`, `_complete`, `_fail`, `_release` | Bail renouvelé ; préparation à la première réservation (jeton de retour, préfixe, message illisible) ; remises, échecs (échéance suivante, retard une fois, expiration 4.4.7, suspension) ; rendu sans essai ; toujours sous la garde du jeton (`lost`, `MAIL_QUEUE_CLAIM_LOST`) | idem |
| `fn::mail_queue_dsn_done`, `_stats`, `_purge` | Avis produits notés une fois ; mesures ; maintenance (fichiers des envois finis, envois de plus de 14 jours, dépôts abandonnés, jetons et compteurs échus) | idem |
| `fn::mail_return_record` | Avis reçu sur une adresse de retour : chaque élément (`final_recipient`, `original_recipient`, `action`, `status`, `diagnostic`) désigne le destinataire de l'envoi dont l'adresse est l'adresse finale ou d'origine (casse ignorée) ; un échec d'un destinataire remis ou relayé → `bounced` ; les autres comptés | idem |
| `fn::mail_queue_dsn_pending` | Avis finaux dus et non produits (panne, arrêt du nœud), transferts compris, repris par le worker | idem |
| `fn::mail_dkim_key_create`, `_activate`, `_signers`, `_pending` | Fiches publiques, activation, clés actives d'un message, travail de `mail.dkim.provision` | idem |
| `fn::mail_dkim_key_list` | Enregistrements DKIM à publier (`<sélecteur>._domainkey.<domaine>`, `v=DKIM1; k=…; p=…`), état de chacun dans `lyxal_infra` (`dns_state`) et résumé de la publication du domaine (`dns`) | `mail.domain.manage`, compte de service |
| `fn::mail_dns_declare`, `fn::mail_dns_sync` | Publication DNS par `lyxal_infra` (« État actuel : publication DNS ») | compte de service (avec `infra.records.declare`), session système |

`fn::mail_recipient_resolve` rend aussi `kind` (`mailbox`, `return`, `report` ou `trap`), `forward_to` et
`backscatter_protection` : une adresse `rp=<jeton>@<domaine>` valide se résout vers son envoi
(`kind: return`, lue par la session SMTP du port 25, sous-lot 6f) ; `fn::mail_submission_get` rend
la réception d'origine d'un transfert (`forward`, pour son avis). Les éléments des
lots du worker (`_complete`, `_fail`, `_renew`, `_release`, `_dsn_done`, `fn::mail_return_record`)
sont contrôlés par appels directs des primitives de `lyxal_core` et
`fn::validation_checks_report` (décision E32) ; les autres fonctions par
`fn::validation_fields_execute`. Rust : un wrapper d'une ligne par fonction dans `MailStore`,
modèles `models/{submission,queue,dkim}.rs`.

Banc : `tests/envoi.test.surql`, `file.test.surql`, `dkim.test.surql`, `retours.test.surql`, `dns.test.surql`
(droits d'expéditeur et usurpations, limites et compteurs, clôture, isolement des
organisations et de l'administrateur, contrat des modules, réservation et garde du jeton,
reprise d'un bail expiré, tentatives, retard, expiration, suspension, avis dus une fois,
événements sans donnée personnelle, clé de lecture de chaque destinataire programmé, adresses de retour) ;
`tests/it/queue.rs` (wrappers, reprise d'un bail, contrat des modules appelé par le nom des
fonctions sans type de `lyxal_mail`).

**Mesure de la réservation** (binaire `surreal` 3.3.4 par HTTP, une requête par appel, environ
25 ms d'authentification comprises dans les réservations ; machine de développement partagée).
La réservation lit l'index d'un seul champ `due_second` (seconde Unix de l'échéance, calculée,
absente hors de l'état `scheduled`) : nommé par `WITH INDEX`, entre deux bornes et sans
`ORDER BY`, SurrealDB 3.3.4 y arrête une lecture à `LIMIT` et rend les secondes dans l'ordre ; les
destinataires d'une page sont ensuite triés par échéance, la dernière seconde d'une page pleine étant
relue entière. Aucune fiche d'échéancier n'est tenue ni retirée : un `DELETE` coûte de 10 à 33 ms
sur RocksDB. Un domaine trouvé suspendu dans une page n'est plus rendu dans les suivantes.

| Lecture seule, 100 destinataires demandés | RocksDB | SurrealKV |
| :--- | :--- | :--- |
| 1 800 échus sur quinze minutes | 39 ms | 49 ms |
| 1 800 échus écartés (domaine exclu, destination suspendue) devant 700 autres | 105 ms | 69 ms |
| 1 300 échus dans deux secondes | 62 ms | 63 ms |
| rien d'échu, après 5 600 destinataires passés | 11 ms | 7 ms |

| Réservation, 5 passes, base complète de l'hôte (150 tables) | RocksDB | SurrealKV |
| :--- | :--- | :--- |
| 20 destinataires, aucune seconde déjà vidée devant | 73 ms | 54 ms |
| 20 destinataires, derrière 900 secondes vidées | 68 ms | 78 ms |
| 20 destinataires, derrière 3 000 secondes vidées | 62 ms | 60 ms |
| 50 destinataires, dans une file de 20 000 à venir | 97 ms | 78 ms |
| 500 destinataires, dans la même file | 358 ms | 298 ms |
| 50 destinataires, derrière 17 000 échus vers une destination suspendue | 325 ms | 362 ms |

Un `UPDATE` d'un destinataire avec ses gardes et ses quatre événements fait l'essentiel d'une
réservation (0,2 ms sans aucun événement, mesure isolée). Objectif retenu par le CTO :
**0,5 ms par destinataire réservé au plus**, soit 2 000 destinataires par seconde et par nœud. Mesuré
ici à 0,67 ms par lot de 500 (333 ms hors authentification) sur une machine déjà chargée au-delà de
ses 4 cœurs : à remesurer sur une machine au repos. Les écritures des résultats (`_complete`,
`_fail`) ne font aucun `DELETE`.

## État actuel : worker d'envoi (sous-lot 6d du lot 6)

Décisions E2 à E13, E18, E22, E24, E28. Rust : `src/outbound/`, `src/dkim.rs`, `src/dsn/`
(écrits pour Lyxal sur le modèle de Mox, Stalwart et KumoMTA : `SOURCES.md` §3.4).

| Élément | Rôle |
| :--- | :--- |
| `OutboundDispatcher` | Worker `lyxal_mail:mail.outbound` (criticité `Required`), un par nœud : réservation par lots de `claim_batch` (50), domaines saturés du nœud écartés ; préparation des envois pas encore préparés ; groupes (envoi, destination) de `recipients_per_transaction` au plus, un envoi par groupe dans le `JoinSet` du worker ; résultat écrit **après chaque transaction** ; avis dus produits ; bail renouvelé toutes les 2 minutes ; lecture de la file toutes les secondes (5 s après une lecture vide), réveil immédiat par `waker()` ; arrêt propre : envois drainés (`drain_timeout`), destinataires non envoyés rendus sans essai compté, connexions closes par `QUIT` ; arrêt brutal : baux expirés repris par la réservation suivante ; base injoignable : « Résultat d'un envoi et panne de la base » |
| `Preparer` | À la première réservation, sous la garde du jeton : fichier lu en flux (empreinte du corps `relaxed`), en-tête contrôlé (un `From`, adresses égales à celles du dépôt, sinon message illisible `5.6.0`), `Message-ID` et `Date` ajoutés s'ils manquent, signatures DKIM des domaines d'auteur (2 au plus), jeton de retour (`OsRng`), préfixe rangé par `fn::mail_queue_prepare` |
| `MxPlan` | MX du résolveur du nœud, triés et mélangés entre préférences égales, 5 MX et 2 adresses par MX, IPv4 puis IPv6 ; MX implicite ; MX nul `5.1.10` et domaine inexistant `5.1.2` définitifs ; panne DNS réessayée ; adresses privées, réservées et du nœud refusées hors essais (`4.4.4`, réessayé) |
| `SmtpConnection` | Accueil, `EHLO` (repli `HELO`), `STARTTLS` opportuniste puis nouvel `EHLO` (une reconnexion en clair après une poignée de main ratée), `AUTH PLAIN` du relais, `PIPELINING` (sinon une commande à la fois), `SIZE`, 8 bits et `SMTPUTF8` contrôlés avant l'envoi (`5.3.4`, `5.6.3`, `5.6.7`), paramètres DSN transmis si `DSN` est annoncé, délais de la RFC 5321 §4.5.3.2, contenu bourré au fil de sa lecture (préfixe puis fichier déchiffré), arrêt avant le `.` final sur un segment altéré |
| `ConnectionPool`, `DestinationLimiter` | Connexions gardées 60 s par (serveur, adresse, mode TLS), `messages_per_connection` au plus ; connexions du nœud et par destination, messages par minute d'une destination réglée (rendus sans essai compté avec la prochaine place) |
| Relais | `[outbound.relay]` : TLS vérifié (`webpki-roots`), STARTTLS exigé ou TLS implicite, `AUTH PLAIN`, identifiants JSON lus dans `lyxal_secrets` à chaque connexion ; tout envoi extérieur y passe (destination unique `relay`) |
| `LocalRoute` | Domaine actif de l'installation : remise par le chemin de réception commun avec le port 25 (`Reception` : antivirus une fois, chaîne du lot 5, avis reçus sur une adresse de retour, transferts d'alias ; voir « retours, rétrodiffusion et transfert ») sans réseau ; résolution au moment de la remise (inconnu `5.1.1`, désactivé `5.2.1`, quota `4.2.2`) ; DKIM vérifié contre les clés actives du domaine expéditeur (servies depuis le coffre-fort, sans DNS), DMARC calculé, SPF et `iprev` `none` ; idempotence de la remise du lot 5 |
| `DkimKeyCache`, `sign_headers`, `DkimProvisioner`, `ReturnToken` | Clés ouvertes 10 minutes ; `DKIM-Signature` `relaxed/relaxed` RSA et Ed25519 (liste de Mox étendue, sur-signée, `t=`, ni `x=` ni `l=`) par `lyxal_crypto::dkim` ; tâche `mail.dkim_provision` (clés générées, `export_pkcs8` vers `lyxal_secrets`, fiche `pending`, enregistrements déclarés à `lyxal_infra` quand l'hôte règle la publication DNS, activée quand `lyxal_infra` dit l'enregistrement publié, sinon quand le TXT lu par le résolveur est identique) ; jeton de 128 bits en base 32 de Crockford |
| `DsnComposer` | Avis des dépôts authentifiés déposés dans la boîte de réception du compte expéditeur (`MAILER-DAEMON@<smtp.hostname>`, déterministe : une reprise ne fait pas de doublon) ; avis d'un transfert **mis en file** vers l'adresse d'enveloppe d'origine (envoi d'origine `dsn`, `MAIL FROM:<>`), seulement si elle était authentifiée à la réception (SPF `pass` sur `MAIL FROM`, ou DKIM `d=` de son domaine ou de son domaine d'organisation : `fn::mail_queue_dsn_wanted`) ; puis notés (`fn::mail_queue_dsn_done`) ; rien pour un module ; compte sans boîte ou adresse refusée par la file : aucun avis, compté |
| `OutboundMetrics`, sonde | Compteurs nommés sans adresse ni domaine (`/metrics` de l'hôte) ; sonde « dégradé » si l'échéance la plus ancienne a plus de 15 minutes de retard, si une clé DKIM attend sa publication depuis plus de 24 heures, ou si un contenu a été illisible dans l'heure |

**Résultat d'un envoi et panne de la base.** Quand le serveur distant a répondu, le message est
parti : si la base ne prend pas le résultat (coupée, sans réponse après 30 s, conflit qui dure), le
travail d'envoi le garde en mémoire et le réécrit après 250 ms, puis en doublant jusqu'à 10 s, sans
limite de durée. Aucun nœud ne renvoie un message dont il connaît le résultat :

* mémoire : ces travaux comptent dans `max_connections` (au plus `recipients_per_transaction`
  résultats chacun) ; quand tous attendent, plus rien n'est réservé ;
* bail : renouvelé dès que la base répond. Tant qu'il ne l'est pas, le nœud ne réserve rien. Un bail
  échu que personne n'a repris reste tenu par son jeton : le résultat est encore écrit. Repris par un
  autre nœud, il est perdu, et la perte est comptée (`recipients_lost`) et journalisée ;
* arrêt propre : les résultats sont réécrits aussitôt, dans le délai `drain_timeout`. Ceux que la base
  refuse encore ne sont pas rendus à la file, et leur nombre est journalisé en erreur ;
* refus définitif (contrôle, garde, permission), rendu trois fois : le lot est repris un destinataire
  à la fois, puis le fautif est réécrit sous une forme réduite (état et code, sans texte ni nom du
  serveur distant). Refusé encore, il est mis de côté : erreur au journal avec son seul code, place
  rendue, bail renouvelé et nouvel essai à chaque renouvellement et à l'arrêt propre. Le nœud ne
  renvoie jamais le message ; au-delà de 10 000 résultats mis de côté, il ne réserve plus rien ;
* mesures `results_waiting` (lots en attente), `results_aside` (mis de côté) et `results_refused`
  (total) ; sonde à « dégradé » tant que l'une des deux premières n'est pas nulle.

**Limite (SMTP livre au moins une fois).** Un message peut partir deux fois si le nœud s'arrête
pendant la panne, brutalement ou au bout de `drain_timeout`, s'il s'arrête avec un résultat mis de
côté que la base refuse toujours, ou si la panne dure plus que le bail et
qu'un autre nœud retrouve la base le premier.

Journal (décision E28) : une ligne par transaction (envoi, nombre de destinataires, destination
désignée par une empreinte BLAKE3 de 12 caractères, sauf `log_recipient_domain = "full"`, route,
étape, durée), sans adresse ni contenu. `iprev` `none` est accepté pour une
remise sans réseau (route locale, avis) ; `not_before` de `fn::mail_queue_release` n'est jamais dans
le passé.

Essais : `tests/it/outbound.rs` contre un faux MX scripté sur une socket locale (envoi signé
vérifié par notre vérificateur, en-tête sur-signé ajouté → `fail`, `PIPELINING`, STARTTLS et
repli en clair par un TLS d'essai, refus temporaire puis nouvel essai, refus définitif et avis
dans la boîte de l'expéditeur relu par `parse_dsn`, MX nul, arrêt brutal pendant la fin des
données puis reprise sans perte, route locale vers une autre organisation avec DKIM `pass`,
`NOTIFY=SUCCESS` vers un serveur sans `DSN` → `relayed`) ; mesures `#[ignore]` (débit,
réservation). STARTTLS réel (`tokio-rustls`) : essais de l'hôte `lyxal-groupware`.

## État actuel : publication DNS (lot 2 de `lyxal_infra`)

Plan validé de `lyxal_infra`, §8 (décisions I13, I14). Le courrier déclare lui-même les
enregistrements DNS de ses domaines par le **contrat public SurrealQL** de `lyxal_infra`
(`fn::infra_records_declare`, `_release`, `_status`, `_subjects`) : `lyxal_infra` (licence
permissive, Noyau) est une dépendance de manifeste du courrier (AGPL), jamais l'inverse ;
aucune dépendance Rust (le crate `lyxal_infra` n'est qu'une dépendance des essais), aucun
événement : `lyxal_infra` ne connaît pas le courrier. Propriétaire `lyxal_mail`, sujet =
identifiant du domaine (`mail_domain:<clé>`, opaque), organisation du domaine.

| Enregistrement | Nom | Cohabitation | Valeur (`[dns.publish]` de `lyxal-groupware`) |
| :--- | :--- | :--- | :--- |
| MX | apex | `exclusive` | `smtp.hostname`, priorité 10 (ou `mx_hosts`) |
| SPF (TXT) | apex | `shared`, préfixe unique `v=spf1` | `v=spf1 a:<smtp.hostname> [ip4:…] [ip6:…] -all`, ou `spf` (exigé avec un relais sortant) |
| DMARC (TXT) | `_dmarc` | `shared`, préfixe unique `v=DMARC1` | `v=DMARC1; p=none` (durcissement domaine par domaine plus tard) |
| DKIM (TXT) | `<sélecteur>._domainkey` | `exclusive` | `v=DKIM1; k=rsa|ed25519; p=…`, une par clé `pending`, `active` ou `retiring` (rotation du lot 13 : l'ancienne clé reste publiée tant qu'elle se retire) |
| Découverte de JMAP (SRV, RFC 8620 §2.2) | `_jmap._tcp` | `exclusive` | `0 1 443 <jmap.host>`, si l'hôte sert JMAP (`config.jmap`) |
| Découverte des agendas et des contacts (SRV et TXT, RFC 6764) | `_caldavs._tcp`, `_carddavs._tcp` | `exclusive` | `0 1 443 <dav.host>` et `path=/dav/`, pour les seuls services que l'hôte sert (`config.dav`) ; retirés avec le service |

Tâche `mail.dkim_provision` (`DkimProvisioner::with_dns`, toutes les 10 minutes) : clés
manquantes créées ; pages de `fn::mail_dns_sync` (domaines actifs dont l'empreinte BLAKE3 de la
déclaration voulue a changé → `fn::mail_dns_declare` ; état relu par
`fn::infra_records_status`, restreint aux enregistrements actuellement voulus du domaine (celui
d'une clé retirée, `releasing` puis `released` jusqu'à la purge de `lyxal_infra`, ne compte pas)
→ `mail_domain_dns.state` et `mail_dkim_key.dns_state` ; sujets
connus de `lyxal_infra` dont le domaine a été **supprimé ou désactivé** → retirés par
`fn::infra_records_release`) ; puis activation : une clé `pending` dont l'enregistrement est
`published` dans `lyxal_infra` (servi par tous les serveurs faisant autorité) est activée sans
question DNS ; sinon, comme avant, quand le résolveur du nœud montre le TXT identique. Une
déclaration identique n'appelle pas `lyxal_infra` ; une rotation (nouvelle clé, clé retirée)
change l'empreinte et redéclare le domaine.

Domaine non couvert par une zone rattachée à `lyxal_infra` (ou `lyxal-server` qui n'héberge
pas le pilotage de l'hébergeur : aucune zone ne peut alors être rattachée) : `unmanaged`, la
publication se fait à la main (`fn::mail_dkim_key_list`) et l'activation par le résolveur reste
en place. Refus de `lyxal_infra` (droit `infra.records.declare` absent du compte de service,
zone qui n'accepte pas l'organisation : `tenants` de la zone, SPF ou DMARC déjà déclarés par un
autre propriétaire) : `mail_domain_dns.state = refused` avec le code `INFRA_*`,
`MAIL_DNS_REFUSED` rendu, compté dans `failed` et noté au journal par ses codes et
l'identifiant du domaine (jamais son nom) ; repris au passage suivant ; l'activation par le
résolveur continue. La session système de `lyxal-groupware` n'a aucun droit à prouver ; un
compte de service du courrier doit porter `mail.worker` **et** `infra.records.declare`.

| Élément | Rôle |
| :--- | :--- |
| `mail_domain_dns` | `mail_domain_dns:⟨<clé du domaine>⟩` : état (`unmanaged`, `pending`, `published`, `conflict`, `failed`, `refused`, `released`), code du dernier refus, empreinte et nombre d'enregistrements de la dernière déclaration acceptée, dates ; écrite par le compte de service, lue par l'administrateur de l'organisation, supprimée avec le domaine |
| `fn::mail_dns_declare` | `{ domain, config : { mx_hosts : 1 à 5 × { priority, host }, spf, dmarc, ttl, mta_sts, dav : { host, services } }, language }` → `{ declared, changed, state, records }` ; `MAIL_DOMAIN_DISABLED`, `MAIL_DNS_REFUSED` (détail `{ domain, code, details }`) |
| `fn::mail_dns_sync` | `{ config, domains, after, subjects, subjects_after, limit (100, 500 au plus), language }` → `{ due, refreshed, released, next, subjects_next }` |

Valeurs de l'hôte contrôlées par `lyxal_core` à chaque appel (`fn::mail__dns_config` : SPF qui
commence par `v=spf1`, DMARC par `v=DMARC1;`, MX par `fn::validation_domain`, durée de vie de
60 à 86 400 s). Banc : `tests/dns.test.surql` (déclaration complète, identique sans appel, deux
domaines dont un sans zone, zone qui refuse l'organisation, compte de service sans
`infra.records.declare`, publication, conflit d'un SPF humain, rotation (clé retirée hors du résumé), valeurs changées,
désactivation, suppression, réactivation, curseurs, droits, événements sans nom, fonctions
internes) ; Rust : `tests/it/dns.rs` (de bout en bout avec la passe de réconciliation de
`lyxal_infra` contre son faux fournisseur : déclaration, écriture, vérification, activation des
clés par le statut `published`, domaine sans zone activé par le résolveur).

## État actuel : synchronisation JMAP (sous-lot 12a du lot 12)

Socle des méthodes `/changes` et des vues JMAP ; méthodes : section suivante.

* **États.** `mail_account.states` garde le dernier numéro de modification de chaque type
  (`mailbox`, `email`, `thread`, `delivery`), écrit avec `modseq`.
* **Un message `\Deleted` n'existe pas pour JMAP** (RFC 8621 §4.1.1) : le drapeau posé détruit
  l'Email, le drapeau retiré le recrée. `mail_message.visible_modseq` dit depuis quand il est visible
  sans interruption ; un déplacement le recopie. Un Email a un seul dossier : `email_id` est unique
  dans le compte, et une remise dans plusieurs dossiers inscrit autant d'Emails du même fil.
* **Compteurs.** `visible_total`, `unread` (ni lu, ni brouillon, ni `\Deleted`), `total_threads` et
  `unread_threads` par dossier, à côté des compteurs d'IMAP qui ne changent pas. La corbeille compte
  à part (RFC 8621 §2) ; donner ou retirer le rôle `trash` recompte les fils partagés.
* **Fils.** `mail_thread` : une fiche par fil, ses messages par dossier. Un fil vide garde sa
  fiche jusqu'à la purge des effacements.
* **Messages du compte par date.** `mail_message.account_order`, du plus récent au plus ancien ;
  page lue par `fn::mail_query_page`.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_account_scope` | contrôle unique du titulaire sur un compte : `{ account, tenant, name, max_message_bytes, default_quota_bytes }` |
| `fn::mail_jmap_states` | `{ mailbox, email, thread, delivery }` |
| `fn::mail_change_states` | `{ accounts : 1 à 500 }` → numéros et volumes de plusieurs comptes : `{ accounts, objects }` ; session système seule ; un compte absent n'est pas rendu |
| `fn::mail_email_changes`, `fn::mail_thread_changes`, `fn::mail_mailbox_changes` | `{ account, since, base, limit (500, 5 000 au plus) }` → `{ created, updated, destroyed, state, base, more }` ; dossiers : `counters_only` en plus |

**Pages.** Un numéro n'est jamais coupé. Tant que `more` est vrai, l'appel suivant renvoie `state`
dans `since` et `base` tel quel : `base` est le point de départ du client, qui décide si un objet est
créé ou modifié pour lui. En cas de doute, l'appel refuse plutôt que de rendre une page fausse :
`MAIL_CHANGES_TOO_OLD` (état sous le plancher des effacements gardés),
`MAIL_CHANGES_UNAVAILABLE` (état inconnu, ou un seul numéro porte plus de `limit` changements).

**Rust.** `MailStore::{account_scope, jmap_states, email_changes, thread_changes, mailbox_changes}`,
`models::{JmapStates, SyncPoint, JmapChanges, MailboxChanges}` ; `AccountGrant` : preuve du contrôle du
titulaire sur un compte, seule entrée des lectures faites ensuite sous la session système.
La structure rangée avec le message porte la taille décodée de chaque partie
(`decoded_size`, si elle diffère de `size`) : `Email/get` n'ouvre pas le fichier pour la donner.

**Essais.** Modèle aléatoire `tests/it/jmap_sync.rs` : remises, drapeaux, `\Deleted` posé puis
retiré, déplacements, copies, effacements, dossiers supprimés, rôle de la corbeille, purge ; des
clients à plusieurs tailles de page n'appliquent que les réponses et doivent retrouver une lecture
complète (messages, fils, dossiers, compteurs). `LYXAL_JMAP_SEED` et `LYXAL_JMAP_STEPS` le rejouent.

**Mesures** (machine partagée de 4 cœurs, avant et après intercalés au hasard, médiane par message) :

| Mesure | Avant | Après | Écart (intervalle à 95 %) |
| :--- | ---: | ---: | ---: |
| Remise entière, côté base | 56,0 ms | 56,6 ms | +0,9 % [−1,1 ; +3,3] |
| Inscription seule, lot de 1 | 25,9 ms | 27,0 ms | +4,4 % [+3,1 ; +5,7] |
| Inscription seule, lot de 32 | 16,3 ms | 17,2 ms | +5,7 % [+3,6 ; +8,3] |
| `$seen`, lot de 100 | 2,65 ms | 2,99 ms | +12,6 % |
| Déplacement, lot de 100 | 13,4 ms | 17,1 ms | +27 % |
| `\Deleted` posé, lot de 32 (24) | 2,62 ms | 5,69 ms | +117 % |
| Effacement d'un message déjà `\Deleted`, lot de 32 (24) | 7,71 ms | 8,09 ms | +5 % |
| Suppression d'un dossier de 512 messages d'un même fil (3) | 8,4 ms | 12,2 ms | +46 % |

Lectures d'un compte de 5 000 messages et 100 dossiers, p95 côté base : `Email/changes` de 100
changements 13 ms, de 500 créations 101 ms, `Thread/changes` 5 ms, `Mailbox/changes` 7 ms, liste des
dossiers 7 ms, 50 messages de la vue de compte 2 ms.

## État actuel : JMAP en lecture (sous-lot 12c du lot 12)

Un logiciel lit une boîte et la tient à jour (`lyxal_mail::jmap`) ; adresses HTTP, connexion et
limites : [`lyxal-groupware`](../../apps/lyxal-groupware/README.md), §4 terdecies.

| Méthodes | Particularités |
| :--- | :--- |
| `Core/echo` | |
| `Mailbox/get`, `/changes` | `updatedProperties` quand seuls les compteurs ont changé ; `myRights` : tout, sauf renommer et supprimer un dossier à rôle |
| `Thread/get`, `/changes` | messages visibles, du plus ancien au plus récent |
| `Email/get`, `/changes` | toutes les propriétés, dont `header:…`, corps et aperçu ; `partId` : numéro de section d'IMAP en tirets (`2-1`) |
| `Email/parse` | message joint, encodé ou non, ou message entier |
| `Quota/get`, `/changes`, `/query`, `/queryChanges` | un quota, `storage`, si le compte en a un ; `queryChanges` répond toujours `cannotCalculateChanges` |

Recherche et écriture : sections suivantes. Une autre méthode répond `unknownMethod`.

* **Isolation.** Un seul contrôle au nom de la personne par requête HTTP
  (`fn::mail_account_scope` → `AccountGrant`), puis des lectures système toujours filtrées par ce
  compte. Un autre `accountId` répond `accountNotFound` sans interroger la base ; l'identifiant d'un
  objet d'autrui est `notFound`, comme un identifiant inventé.
* **Compte désactivé** : lisible, annoncé `isReadOnly` ; une écriture répond
  `accountReadOnly`.
* **États.** `1.<state>`, ou `1.<state>.<base>` au milieu d'une synchronisation par pages. `Quota` :
  `1.<volume>` ou `1.<volume>.<limite>`. Un état illisible ou trop vieux répond
  `cannotCalculateChanges`.
* **`ids: null`** : tous les objets s'ils sont 500 au plus, sinon `requestTooLarge`.
* **`/changes` sans `maxChanges`** : 500 changements ; si un seul geste en porte davantage, 5 000.
* **Lecture des fichiers.** Seulement si une propriété le demande (champ d'en-tête, corps, aperçu) et
  par plages, huit fichiers à la fois. Aperçu : 4 Kio lus (16 Kio pour du HTML), 256 caractères au
  plus, gardés dans un cache de 8 Mio par nœud.
* **Mémoire.** La requête, les octets lus et les réponses tiennent dans une même réserve, bornée par
  l'hôte (`max_response_bytes`). Au-delà, la méthode répond `requestTooLarge` ; budget du nœud
  épuisé : `serverUnavailable`. Une méthode dispose de 30 s.
* **Erreurs.** `lyxal_mail::jmap::error` traduit les codes `MAIL_*` ; le journal ne reçoit que le code.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_jmap_mailboxes` | dossiers, compteurs et abonnement, avec l'état |
| `fn::mail_email_get` | `{ account, ids? (500 au plus), parts? (envelope, structure, content) }` → `{ emails, missing, more, state }` |
| `fn::mail_thread_get` | `{ account, threads? (500 au plus), max_emails? }` → `{ threads: [{ id, emails }], missing, more, total, state }` ; les messages sont comptés dans `mail_thread` avant d'être lus, pour réserver leur mémoire |

**Rust.** `MailJmap` (méthodes et contenus du courrier) s'inscrit dans
[`lyxal_jmap::service::JmapServer`](../lyxal_jmap/README.md), qui exécute une requête sans rien savoir du
courrier.

**Mesures** (`jmap_measures` de l'hôte, 30 décembre 2026 : client en HTTPS sur une connexion gardée,
hôte non optimisé, serveur SurrealDB 3.3.4 en mémoire, machine de 4 cœurs partagée avec d'autres
compilations ; boîte de 5 000 messages de 2 Kio en fils de trois, 96 dossiers). Seul l'aperçu à
froid manque son objectif. **Non mesurée, à refaire sur le vrai serveur** : une boîte de 100 000
messages (`LYXAL_JMAP_MESSAGES=100000`, chargement d'environ 25 minutes, base de 2 Go environ).

| Requête | Médiane | 95ᵉ centile | Objectif |
| :--- | ---: | ---: | ---: |
| Session | 17 ms | 20 ms | 50 ms |
| `Email/get` de 50, métadonnées | 35 ms | 40 ms | 100 ms |
| la même avec aperçu, à froid | 414 ms | 450 ms | 300 ms |
| la même avec aperçu, en cache | 41 ms | 52 ms | 120 ms |
| `Email/changes` de 100 changements | 28 ms | 32 ms | 60 ms |
| `Mailbox/get` de 96 dossiers | 27 ms | 35 ms | 50 ms |
| `Email/get` de 50, puis `Thread/get` | 52 ms | 59 ms | |

## État actuel : recherche JMAP (sous-lot 12d du lot 12)

| Méthodes | Particularités |
| :--- | :--- |
| `Mailbox/query`, `/queryChanges` | filtre, tri, `sortAsTree`, `filterAsTree` ; `queryChanges` répond toujours `cannotCalculateChanges` |
| `Email/query` | tous les filtres de la RFC 8621 ; tris `receivedAt`, `sentAt`, `size`, `from`, `to`, `subject`, `hasKeyword` ; `collapseThreads`, `position`, `anchor`, `calculateTotal` |
| `Email/queryChanges` | trié par `receivedAt`, sans `collapseThreads` ; filtres sur ce que porte le message : dossiers, dates, taille, pièce jointe, mots-clés, et leurs `AND`, `OR`, `NOT` ; 20 000 messages au plus devant le plus ancien apparu. Sinon `cannotCalculateChanges` |
| `SearchSnippet/get` | sujet et passage du corps, mots trouvés entre `<mark>` et `</mark>`, tout le reste échappé |

* **Chemins.** Trié par réception décroissante, sans texte : la clé de date du dossier ou du compte
  est lue fenêtre après fenêtre, jusqu'à la page demandée. Un autre tri, un total que les compteurs
  ne donnent pas ou une position comptée depuis la fin obligent à tout lire. Un texte part de ce que
  trouve l'index ; les autres messages ne sont lus que si le filtre peut leur convenir (`OR`, `NOT`).
* **Texte.** Comme IMAP : par la racine des mots dans `text` et `body`, par leur début dans les
  adresses et le sujet. Des mots entre guillemets doivent tous être présents, pas forcément côte à
  côte. Un contenu pas encore indexé est lu et comparé.
* **Jamais de résultat incomplet.** Au-delà de 200 000 messages parcourus, 50 000 trouvés par un
  texte, 2 000 contenus ou 256 Mio à lire faute d'index : `unsupportedFilter`, ou `unsupportedSort` si
  seul le tri oblige à tout lire. Sans index sur le nœud, `text`, `body` et les en-têtes absents de
  l'enveloppe répondent aussi `unsupportedFilter`.
* **Mémoire.** Prise sur la requête avant chaque lecture : fenêtres, clés de l'index (comptées
  d'abord au-delà de 10 000), contenus, extraits. Un tri ou un extrait abandonné garde la sienne
  jusqu'à sa fin.
* **Isolation.** Comme la lecture. Un dossier inconnu ou d'autrui donne une liste vide ; un message
  d'autrui est `notFound` dans `SearchSnippet/get`.
* **`queryState`** est l'état `Email` : tout changement de message le change.
* **`queryChanges` d'une liste filtrée.** Les messages touchés depuis l'état donné (1 000 au plus) sont
  relus par la requête : tous sont dans `removed`, ceux qui conviennent encore reviennent dans `added`
  avec leur rang (500 au plus). L'état est relu à la fin : s'il a bougé, une reprise, puis
  `cannotCalculateChanges`. Refusés : texte et en-têtes (un index refait change la liste sans changer un
  message), mots-clés de fil, et une liste qui ne porte que sur un dossier supprimé.
* **Extraits.** 256 Kio de texte lus par message, 16 Mio par appel ; au-delà, `preview` vaut `null`.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_email_query` | `{ account, criteria?, mailbox?, after?, limit? (500, 5 000 au plus), messages?, texts?, keys? }` → `{ rows, matched?, unindexed, next?, state }` : une fenêtre, ou les messages nommés |
| `fn::mail_email_query_changes` | `{ account, since, mailbox?, max_changes? }` → `{ removed, added: [{ id, rank }], total, state }` |
| `fn::mail_search_account_resolve` | textes cherchés dans l'index de tout un compte ; au-delà de `max_keys` messages, seulement leur nombre ; session système seulement |

`fn::mail_search_check` reçoit la portée du programme : IMAP (`mailbox`) garde ses feuilles, JMAP
(`account`) ajoute dossiers, pièce jointe et mots-clés du fil.

**Rust.** `lyxal_mail::jmap::{filter, query, text}`, `SearchIndex::resolve_account`.

**Essais.** `tests/jmap_requetes.test.surql` ; `tests/it/jmap_sync.rs` : des listes tenues par
`queryChanges` pendant les suites aléatoires, comparées à chaque fois à la requête relancée ;
`jmap_search.rs` et `jmap.rs` de l'hôte, en HTTPS.

**Mesures** (mêmes conditions que la lecture) :

| Requête | Médiane | 95ᵉ centile | Objectif |
| :--- | ---: | ---: | ---: |
| `Email/query` de 50 puis `Email/get` métadonnées, un dossier | 48 ms | 53 ms | 100 ms |
| la même, tout le compte | 60 ms | 72 ms | 120 ms |
| la même, un dossier, 50 fils et leur total | 76 ms | 86 ms | |
| non lus d'un dossier | 35 ms | 38 ms | |
| texte rare (un message) | 36 ms | 40 ms | |
| texte présent dans les 5 000 messages | 766 ms | 841 ms | |
| tout le compte trié par sujet | 605 ms | 650 ms | |
| tous les fils du compte, avec leur total | 199 ms | 212 ms | |
| mot-clé dans le fil, trop rare pour remplir la page | 803 ms | 861 ms | |
| `Email/queryChanges` de 100 drapeaux | 29 ms | 32 ms | |
| `Mailbox/query` de 96 dossiers en arbre | 26 ms | 28 ms | |
| `SearchSnippet/get` de 50 | 461 ms | 497 ms | |

## État actuel : JMAP en écriture (sous-lot 12e du lot 12)

Un logiciel téléverse, écrit un brouillon, range, étiquette et supprime ; l'envoi est à la section suivante.

| Méthodes | Particularités |
| :--- | :--- |
| `Mailbox/set` | dans n'importe quel ordre : enfant avant son parent, noms ou places échangés, parent et enfant supprimés ensemble ; nom nettoyé, rendu s'il change ; un dossier à rôle garde son nom et sa place |
| `Email/set` | création d'après des propriétés, texte et contenus téléversés ; modification des mots-clés et du dossier ; destruction définitive |
| `Email/import`, `Email/copy`, `Blob/copy` | `receivedAt` absent : date du dernier serveur traversé ; `onSuccessDestroyOriginal` ajoute la réponse d'un `Email/set` |
| Téléversement | `MailJmap::upload` ; adresse et limites : [`lyxal-groupware`](../../apps/lyxal-groupware/README.md), §4 terdecies |

* **Un message a un seul dossier** : plusieurs dans `mailboxIds` donnent `tooManyMailboxes`, aucun
  `invalidProperties`. `$deleted` est refusé : un message `\Deleted` n'existe pas pour JMAP.
* **Tout ou rien par objet.** Chaque objet est écrit dans sa transaction, dossier et mots-clés
  ensemble ; les mêmes changements sont réunis par 50 messages. Un conflit est rejoué ; une issue
  inconnue ne l'est jamais et répond `serverPartialFail`, comme une panne après une première
  écriture : le client relit.
* **États.** `ifInState` est comparé dans la transaction de la première écriture. `oldState` est
  l'état juste avant ; il vaut `null` si un autre logiciel a écrit entre deux objets de l'appel.
* **Création rejouée après une coupure** : refusée avec `ifInState` (`stateMismatch`) ; sans lui, un
  double est possible, comme avec `APPEND` d'IMAP.
* **Durée.** Après 20 s, aucun objet n'est commencé : les restants répondent `rateLimit`. Un dossier
  supprimé avec ses messages est vidé par 100 ; s'il est trop plein pour un appel, le même appel
  reprend où le premier s'est arrêté.
* **Isolation.** Comme la lecture, et chaque fonction rattache elle-même messages, dossiers et
  contenus au compte contrôlé ; un objet d'autrui répond comme un inconnu. `Email/copy` et
  `Blob/copy` contrôlent aussi le compte d'origine (`fromAccountNotFound`).
* **Contenus téléversés** (`U<clé>`) : chiffrés comme le courrier, lisibles par leur seul compte,
  50 Mo au plus et jamais plus que la taille d'un message. 1 Gio et 1 000 fichiers en attente par
  compte : les plus anciens partent d'abord, sauf ceux de moins d'une heure ; retirés après un jour
  par `mail.maintenance`. Une place réservée et jamais remplie est rendue après une heure.
* **Mémoire** prise avant chaque lecture et chaque calcul, dans la classe des dépôts : quatre fois
  la taille d'un message au plus par appel, et 2 Mio pour ses parties ; 16 Mio par téléversement.
  Un message est écrit dans une place prise en une fois et arrêtée à cette taille : celui qui
  tient dans la limite n'est jamais refusé.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_email_create` | `{ account, if_state?, message }` → `{ email_id, thread, size, old_state, new_state }` |
| `fn::mail_email_update` | `{ account, if_state?, emails (50 au plus), mailbox?, add?, remove?, replace? }` → `{ updated, missing, … }` |
| `fn::mail_email_destroy` | `{ account, if_state?, emails (50 au plus) }` → `{ destroyed, missing, … }` |
| `fn::mail_jmap_mailbox_create`, `_update`, `_destroy` | un dossier créé ou supprimé ; plusieurs modifiés ensemble, tout ou rien |
| `fn::mail_upload_begin`, `_commit`, `_release` | place réservée, fichier rattaché, écriture abandonnée |
| `fn::mail_upload_open`, `_purge` | fichiers du compte, protégés une heure de plus ; retrait des échus |

**Rust.** `lyxal_mail::jmap::{set, email_set, mailbox_set, compose, upload}` ;
`MailIngest::{store_content, store_upload}`, communs avec IMAP.

**Essais.** `tests/jmap_ecriture.test.surql`, `tests/televersements.test.surql` ;
`tests/it/jmap_write.rs` (dont la copie entre les deux comptes d'une personne membre de deux
organisations, et des écritures simultanées) ; `tests/it/jmap_sync.rs` : deux écritures sur cinq
passent par `Email/set` et `Mailbox/set`, `oldState`, `newState` et chaque réponse comparés à une
lecture complète ; `jmap_write.rs` et `jmap.rs` de l'hôte, en HTTPS.

**Mesures** (`jmap_write_measures` de l'hôte, 30 décembre 2026 : mêmes conditions que la lecture,
mais SurrealDB sur disque (RocksDB) et boîte de 2 000 messages, une seule passe, machine chargée) :

| Écriture | Médiane | 95ᵉ centile |
| :--- | ---: | ---: |
| Brouillon de 2 Kio créé | 301 ms | 365 ms |
| 100 messages rangés dans un autre dossier | 8,3 s | 9,3 s |
| Message de 2 Kio importé | 362 ms | 455 ms |
| 25 Mio téléversés (3 essais) | 3,6 s | 4,4 s |
| 100 messages supprimés (1 essai) | 7,2 s | |

Ranger et supprimer sont lents pour tous les protocoles : voir « Suppressions lentes de SurrealDB »
dans la [`ROADMAP.md`](ROADMAP.md).

## État actuel : identités et envoi JMAP (sous-lot 12f du lot 12)

Un logiciel envoie un message rangé, tout de suite ou plus tard, suit son sort et l'annule.
Méthodes et capacité `submission` : seulement avec la permission `mail.send`.

| Méthodes | Particularités |
| :--- | :--- |
| `Identity/get`, `/changes`, `/set` | une identité automatique par adresse permise (compte, alias qui le nomme dans `senders`), qu'on règle sans pouvoir la supprimer ; 50 autres au plus ; une adresse retirée emporte les siennes |
| `EmailSubmission/get`, `/changes`, `/query`, `/queryChanges` | envois faits par JMAP, jusqu'à 14 jours après leur fin ; 10 000 au plus par requête ; `dsnBlobIds` toujours vide ; `queryChanges` toujours refusé (`cannotCalculateChanges`) |
| `EmailSubmission/set` | envoi, annulation, retrait de l'historique (l'envoi continue) ; `onSuccessUpdateEmail`, `onSuccessDestroyEmail` ajoutent la réponse d'un `Email/set` |

* **Mêmes contrôles que les ports 587 et 465** (`submission::submit`) : un seul `From`, adresses
  permises, antivirus, limites et compteurs. `From` doit en plus contenir l'adresse de l'identité.
  Le message mis en file est une copie sans `Bcc` ; celle rangée chez la personne le garde.
* **Paramètres d'enveloppe** : `HOLDFOR`, `HOLDUNTIL`, `RET`, `ENVID`, `SMTPUTF8`, `BODY`, `SIZE`,
  `REQUIRETLS` ; `NOTIFY`, `ORCPT`. Tout autre est refusé, jamais ignoré.
* **Départ différé** : 30 jours au plus, 100 envois en attente par compte. Compte, organisation,
  identité et droit d'expéditeur sont relus au départ ; s'il en manque un, compte suspendu compris,
  l'envoi échoue (`5.7.1`) et la personne reçoit l'avis habituel. Un avis rappelle la demande
  (`Future-Release-Request`).
* **Annulation** tout ou rien. `undoStatus: "pending"` et la réussite de l'annulation reposent sur la
  même fonction, `fn::mail_submission_undo` : l'envoi n'est pas encore préparé. Réglage
  d'organisation `send_undo_seconds` (0 à 120, 0 par défaut) : délai avant le premier essai.
* **Coupure.** L'identifiant de l'envoi est connu avant la mise en file : le serveur le relit et ne
  refait jamais un envoi. Coupé avant le rangement, le brouillon reste en place et l'envoi se lit par
  `EmailSubmission/get`. Si personne ne sait : `serverPartialFail`.
* **Droit retiré en cours de session** : `forbiddenToSend` ; l'historique reste lisible.
* **Isolation.** Email et identité doivent être du compte contrôlé ; ceux d'autrui répondent comme
  absents (`invalidProperties`). L'administrateur ne lit aucun envoi.
* **Mémoire** prise avant la lecture du message (taille connue de la base) et avant celle des
  destinataires. **Mesures** : envois, différés, annulations, refus par type ; jamais d'adresse, de
  sujet ni de réponse d'un serveur.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_identity_list`, `_changes` | identités du compte, changements et état |
| `fn::mail_identity_create`, `_update`, `_delete` | `{ account, if_state?, … }` → `{ identity, old_state, new_state }` |
| `fn::mail_jmap_submission_list`, `_recipients` | envois, puis leurs destinataires (5 000 par appel) |
| `fn::mail_jmap_submission_changes`, `_query`, `_delete` | changements ; critères et clés de tri ; retrait de l'historique |
| `fn::mail_submission_begin` (`jmap`), `_commit` (`if_state`), `_cancel` | dépôt, mise en file et annulation communs à tous les envois |

**Rust.** `lyxal_mail::jmap::{identity, submission, metrics}`, `lyxal_mail::submission::submit`.

**Essais.** `tests/jmap_envoi.test.surql`, `tests/identites.test.surql` ; `tests/it/jmap_submission.rs`
(vrai worker et serveur de destination, dont coupures à chaque étape et suite tirée au hasard tenue par
`/changes`) ; `jmap_submission.rs` de l'hôte, en HTTPS, entre deux personnes.

**Mesures** (`jmap_submission_measures`, 30 décembre 2026, serveur SurrealDB sur la même machine,
essais compilés sans optimisation ; médianes) :

| Mesure | RocksDB | SurrealKV |
| :--- | ---: | ---: |
| Envoi d'un message de 10 Kio | 142 ms | 123 ms |
| Envoi d'un message de 25 Mio | 6,1 s | 5,5 s |
| Annulation | 34 ms | 28 ms |
| 50 envois simultanés d'un compte, jusqu'au dernier résultat écrit | 4,8 s | 3,9 s |
| `EmailSubmission/get`, 500 envois | 277 ms | 296 ms |
| `EmailSubmission/query`, 500 envois | 28 ms | 36 ms |

## État actuel : absence et scripts par JMAP (sous-lot 12g du lot 12)

Une personne règle sa réponse d'absence sans toucher à ses filtres, et gère les mêmes scripts que
par ManageSieve. Les deux capacités ne sont annoncées que si le nœud exécute les filtres (`[sieve]`).

| Méthodes | Particularités |
| :--- | :--- |
| `VacationResponse/get`, `/set` | un seul objet, `singleton` ; sujet de 255 caractères, texte de 32 Kio et HTML de 64 Kio au plus (`tooLarge`) |
| `SieveScript/get`, `/set`, `/query`, `/validate` | `existingId` quand le nom est pris ; script refusé : `invalidSieve` et la ligne ; `blobId` immuable, périmé dès que le texte change ; un script ne se joint pas à un message |

Ces types n'ont ni `/changes` ni `/queryChanges` (RFC 8621 §8, RFC 9661) : `unknownMethod`.

* **L'absence n'est pas un script.** Sa fiche (`mail_vacation`) est à part : l'activer, la changer ou
  l'arrêter n'écrit rien dans `mail_sieve_script`, et l'inverse. Seule la personne la lit.
* **Dates** : heure du serveur, en UTC, à la réception ; début inclus, fin exclue.
* **À la remise** (port 25, route locale entre organisations), après le script de la personne :
  réponse de l'adresse principale, enveloppe vide, une fois par correspondant tous les 7 jours et par
  absence. Corriger le texte ne répond pas de nouveau à tout le monde ; remettre en service, si.
* **Silence** : script qui a déjà traité un `vacation`, message écarté, refusé, redirigé sans copie,
  rangé seulement en « Junk » ou « Corbeille », indésirable ou en quarantaine ; expéditeur vide,
  automatique ou de liste, avis ou rapport, adresse de la personne absente de `To` et `Cc` ; message
  venu de la personne elle-même (enveloppe, `From`, `Sender`, alias et sous-adresses compris).
* **Le message d'abord.** Absence illisible, refusée ou en erreur : message remis, motif compté. Seule
  une base injoignable refuse la remise pour un temps.
* **Texte.** Engendré par `lyxal_mail_proto::sieve::absence` : les textes entrent comme des chaînes,
  jamais comme du code ; HTML envoyé tel quel, sans ressource ajoutée ; en-têtes ASCII. Sans texte :
  une phrase en français et une en anglais.
* **Compte désactivé** : rien n'est remis, donc rien ne répond.
* **Retirer `mail.send` n'arrête pas les réponses automatiques.** Une absence ou un script `vacation`
  répond encore : la réponse est déposée par le service de remise, sans contrôle de cette
  permission. Pour les arrêter, un administrateur a deux moyens :
  * **une personne** : désactiver son compte, `fn::mail_account_update({ account, state: "disabled" })`
    (permission `mail.domain.manage`). Le compte ne reçoit alors plus de courrier ;
  * **tout un nœud** : `[sieve] enabled = false`. Filtres et absences de tous ses comptes s'arrêtent.

  Il ne peut pas arrêter les seules réponses d'une personne : elle seule lit et règle son absence et
  ses scripts (`ROADMAP.md`). Une réponse déjà en file part quand même.
* **Activation d'un script** : dans la même requête, seulement si tous les objets ont réussi ; arrêt
  puis mise en service en une transaction. Un script actif le reste quand son texte change. Une
  écriture par ManageSieve change l'état JMAP.
* **Isolation.** Script d'autrui, `blobId` compris, et script inconnu : même réponse.
* **Mémoire** : 6 Mio réservés pour une réponse, seulement quand elle est possible. **Mesures** :
  `sieve_absences`, `sieve_absences_skipped_<motif>` ; jamais d'adresse, de nom ni de texte.

| Fonction | Contrat |
| :--- | :--- |
| `fn::mail_vacation_get`, `_set` | `{ account }` → `{ vacation, state }` ; fiche entière et `if_state` → `{ old_state, new_state }` |
| `fn::mail_vacation_prepare` | compte de service : absence en cours, adresses du compte, dossiers « Junk » et « Corbeille » |
| `fn::mail_jmap_sieve_list` | `{ account, scripts? }` → scripts sans leur texte, inconnus, état |
| `fn::mail_jmap_sieve_create`, `_update`, `_delete`, `_activate` | `{ account, if_state?, … }`, sur les fonctions de ManageSieve : mêmes limites, même garde |

**Rust.** `lyxal_mail::jmap::{vacation, sieve}`, `lyxal_mail::sieve::absence`.

**Essais.** `tests/absence.test.surql`, `tests/jmap_filtres.test.surql` ; `tests/it/absence.rs` (vraie
session SMTP et route locale), `tests/it/jmap_sieve.rs` ; `jmap_sieve.rs` de l'hôte, en HTTPS, jusqu'au
serveur de destination ; cible de fuzzing `sieve_absence`.

**Mesures** (30 décembre 2026, machine de développement à 4 cœurs). Résolution d'un destinataire
(`fn::mail_recipient_resolve`, 300 appels entrelacés avec la version d'avant, moteur en mémoire) :

| Cas | Avant | Après |
| :--- | ---: | ---: |
| Compte sans absence, médiane | 10,3 ms | 10,7 ms |
| Alias de deux comptes, sans absence, médiane | 10,2 ms | 10,8 ms |
| Compte absent, textes de 90 Kio, médiane | 10,1 ms | 10,8 ms |

Remise entière d'un message de 10 Kio (`measures_delivery_with_and_without_a_script`, 200 remises,
base embarquée, essais compilés sans optimisation) :

| Cas | p50 | p95 |
| :--- | ---: | ---: |
| Sans script ni absence | 112 ms | 131 ms |
| Absence, déjà répondu à cette personne | 127 ms | 138 ms |
| Absence, réponse neuve | 227 ms | 248 ms |
| Script `vacation`, réponse neuve | 238 ms | 265 ms |
## État actuel : temps réel JMAP (sous-lot 12h du lot 12)

Une connexion ouverte apprend qu'un type a changé, puis lit les changements par les méthodes
`/changes`. Elle ne reçoit que des numéros d'état : jamais un sujet, une adresse ni un identifiant de
message. Types : `Mailbox`, `Email`, `Thread`, `EmailDelivery`, `Identity`, `EmailSubmission`,
`VacationResponse`, `SieveScript`, `Quota` ; chaque valeur est celle que rend `Foo/get`.
`EmailDelivery` ne change qu'à la réception d'un message, pas quand la personne en dépose un.

| Module | Rôle |
| :--- | :--- |
| `changes::ChangesWorker` | worker supervisé `lyxal_mail:mail.changes` : deux requêtes `LIVE` par nœud, sur `mail_account` et `mail_object_state`, chaînes constantes, connexion fixe de la session système |
| `changes::ChangeHub` | répartit en mémoire ; un abonné ne reçoit que son compte, et le plus haut numéro de chaque type, jamais une file |
| `jmap::push::Follower` | une connexion : états, identifiant, regroupement, contrôle des droits, sans HTTP |
| `lyxal-groupware`, `src/jmap/{push,event_source,web_socket}` | EventSource (RFC 8620 §7.3) et WebSocket (RFC 8887) |

* **Aucune requête par connexion** pour les changements : la notification porte déjà les numéros.
* **Aucune perte.** La connexion s'abonne, puis lit ses états. Un client qui rend un identifiant
  différent des états présents, ou illisible, est prévenu aussitôt ; identique, il ne reçoit rien.
* **Regroupement** : 100 ms, puis un message par seconde au plus et par connexion.
* **Droits** : le worker contrôle ensemble les sessions de toutes les connexions du nœud, toutes les 30 s,
  par lots de 500 (`fn::auth_app_password_permitted`, session système). Session, mot de passe, identité,
  adhésion, politique ou permission perdus : les connexions de cette session se ferment, et elles seules
  (jamais celles d'une autre session du même mot de passe). Un compte supprimé ferme aussitôt. Une base
  injoignable ne ferme rien avant 5 minutes. Une requête du WebSocket refusée demande un contrôle immédiat.
* **Aucune session de base gardée** : seule une requête du WebSocket en demande une, le temps de sa réponse.
  Leur nombre est borné par nœud (`lyxal_host::persons`) ; une connexion IMAP garde la sienne.
* **Relecture** : le worker relit les seuls comptes suivis, par lots de 500, toutes les 30 s. Elle couvre une
  requête `LIVE` perdue, et la limite de volume de l'organisation, que rien n'annonce.
* **Requête `LIVE` perdue** : rouverte à part, contrôlée chaque minute par `INFO FOR TABLE`. Sonde « dégradé »
  après une minute ; connexions fermées après 5 minutes sans requête ni relecture. La veille d'IMAP garde
  son propre repli.
* **Notifications en rafale** : une transaction annonce autant de changements que de messages écrits, 500 au
  plus. Le serveur de base doit les laisser attendre (`SURREAL_WEBSOCKET_RESPONSE_CHANNEL_SIZE`, liste de mise
  en production des hôtes) ; sinon il ferme la connexion, et la requête est rouverte.
* **Écriture déjà en cours à l'ouverture** : validée après la première relecture, elle échapperait à la
  requête comme à la relecture. Une seconde relecture suit donc chaque ouverture, 30 s plus tard, et
  réveille aussi les sessions IMAP.

**Identifiant de requête du WebSocket** : 256 octets au plus. Il revient dans chaque réponse ; plus long, la
requête est refusée (`notRequest`) sans le répéter. Les types suivis (64 noms de 64 octets au plus) sont gardés
dans la mémoire réservée de la connexion ; un `pushState` de plus de 256 octets est lu comme un état inconnu.

**Pas de navigateur.** Un en-tête `Origin` est refusé sur le WebSocket (décision J3) : un navigateur
l'envoie toujours, et enverrait le mot de passe gardé pour ce nom depuis la page de n'importe quel site.
Un `EventSource` de navigateur ne sait pas non plus envoyer de mot de passe choisi. L'écran de Lyxal ne
reçoit donc pas ces notifications aujourd'hui, et rien n'est décidé sur leur chemin : voir
[`ROADMAP.md`](ROADMAP.md), « Notifications vers l'écran de Lyxal ».

Essais : `tests/it/jmap_push.rs` (neuf types, suites tirées au hasard, requêtes coupées, droits),
`apps/lyxal-groupware/tests/it/jmap_push.rs` (deux protocoles en TLS). Mesures :
`apps/lyxal-groupware/tests/it/jmap_push_load.rs`.

| Mesure (1 000 connexions, base RocksDB, binaire optimisé, machine partagée à 4 cœurs) | EventSource | WebSocket |
| :--- | :-: | :-: |
| Écriture → notification reçue, 50 écritures par seconde, p50 / p95 / max (objectif p95 500 ms) | 124 / 139 / 219 ms | 125 / 138 / 178 ms |
| Écriture d'un compte, p50 / p95 (19 / 37 ms sans connexion) | 22 / 37 ms | 23 / 40 ms |
| Nœud au repos, contrôles compris (objectif 5 % d'un cœur ; 0,9 à 1,0 % sans connexion) | 1,5 % | 1,3 % |
| Mémoire résidente / réservée par connexion (objectif 100 Kio résidents) | 89 / 128 Kio | — / 128 Kio |
| Les 1 000 reviennent d'un coup : ouverture p50 / p95 / max | 31 / 63 / 133 s | 20 / 60 / 66 s |
| Pendant cette vague, connexion IMAP neuve, p50 / p95 | 154 / 503 ms | 234 / 727 ms |
| Pendant cette vague, requête JMAP neuve, p50 / p95 | 45 / 173 ms | 53 / 299 ms |

La ligne EventSource « au repos » date du 1er janvier 2027, les quatre cœurs occupés par d'autres
programmes : à remesurer au calme, comme les écritures et les retours en masse, faussés ce jour-là.

**1 000 personnes qui relisent leur boîte toutes les dix secondes** (`Email/query` et `Email/get`),
pendant que dix messages arrivent par seconde (`jmap_readers_load`) : **non mesuré, à refaire sur le vrai
serveur**. Sur cette machine (quatre cœurs occupés, environ 1,5 laissé à la base), la base ne suit pas :
elle sature dès 300 personnes, avec environ 13 lectures par seconde et des lectures de plusieurs
secondes. Ce que ces essais apprennent pour choisir le serveur :

* **Ce qui tient la mémoire d'une base surchargée, ce sont les requêtes qui attendent**, 1 à 2 Mio
  chacune. Ni les caches ni les requêtes `LIVE` : 0,5 Gio avant les lectures, et la mémoire redescend
  à 0,7 Gio quand elles cessent. `surreal` a été tué à 9,4 Go parce que l'essai ajoutait des remises sans limite.

  | 300 personnes, 10 remises par seconde demandées | Mémoire la plus haute de `surreal` |
  | :--- | ---: |
  | lectures seules (100 par seconde demandées) | 1,1 Gio |
  | remises sans limite (jusqu'à 3 150 en attente) | 4,3 Gio |
  | 50 remises au plus à la fois | 1,1 Gio |

* SurrealDB n'a pas de limite utile au nombre de requêtes simultanées (1 048 576) : c'est aux hôtes de
  borner les leurs, et au processeur de suivre. Le nœud, lui, n'a pris que 10 % d'un cœur.

Places et mémoire rendues en moins de 50 ms après la mort de tous les clients. **Côté base**, les
contrôles des droits de 1 000 mots de passe différents se voient à peine : 19 % d'un cœur, contre 17 %
sans connexion. Ils coûtaient 62 % quand chaque connexion faisait le sien ; un lot de 500 prend environ
0,2 s de processeur toutes les 30 s.

## État actuel : notifications application fermée (sous-lot 12i du lot 12)

Un logiciel fermé est réveillé par le service push de son appareil (`PushSubscription`, RFC 8620 §7.2).
Il reçoit un `StateChange`, mêmes types et mêmes numéros que le temps réel : jamais un sujet, une adresse
ni un nom. Le corps est chiffré pour l'appareil (RFC 8291) ; le service push ne voit que l'heure et la
taille. Actif avec `[jmap] push = true` ; sinon ni capacité `webpush-vapid` ni méthodes.

| Code | Rôle |
| :--- | :--- |
| `lyxal_jmap::subscription` | syntaxe de `PushSubscription/get` et `/set`, sans rien du courrier |
| `jmap::push_subscription` | les deux méthodes |
| `push::PushWorker` | worker supervisé `lyxal_mail:mail.jmap_push`, sur chaque nœud |
| `push::{services, sender, vapid, revoked}` | état des services push, une requête, clé VAPID, révocation |

**Un abonnement.** Créé, il reçoit une seule requête : un code. Elle n'est jamais refaite, car la RFC
interdit toute autre requête avant la preuve ; si elle se perd, le logiciel recrée l'abonnement. Le
logiciel rend le code, et les changements partent. Sans preuve, l'abonnement est détruit après 24 h.

* **Il n'est qu'au mot de passe d'application qui l'a créé.** Pour tout autre, même de la même personne,
  il est absent. Il expire après 7 jours, 30 au plus, jamais après ce mot de passe.
* **Adresse permise** : services connus de Google, Mozilla, Apple et Microsoft au port 443, et noms
  exacts de `push_hosts`. Le nom est résolu et contrôlé à chaque envoi ; réseaux internes refusés, aucune
  redirection suivie.
* **Adresse secrète** : elle suffit pour écrire à l'appareil. Scellée en base avec les clés, elle n'est dans
  aucune réponse, erreur, mesure ni journal. L'hôte fait taire sous
  `info` les bibliothèques HTTP, qui écriraient le nom du service joint (`lyxal_host`).
* **20 abonnements** par compte, et 20 créations par heure, même détruites depuis.

**Un envoi.** Ce qui est comparé est l'état, pas un événement : un arrêt ou une requête `LIVE` coupée ne
perd rien, et un doublon est sans effet.

1. Le hub des changements réveille le worker pour les seuls comptes qui ont un abonnement. Un balayage par
   minute compare tous les abonnements à leur compte, et suffirait seul.
   Il lit des pages de 1 000, 30 s au plus chacune ; une page en échec est relue 5 s plus tard, sans
   reprendre les précédentes.
2. `fn::mail_push_claim` réserve (bail de 2 minutes, génération) : deux nœuds n'envoient jamais le même. Le
   mot de passe est recontrôlé à ce moment ; perdu, l'abonnement est détruit.
3. La requête part hors de toute transaction : 10 s au plus, un essai, 16 à la fois par nœud et 4 par
   service. `Urgency` vaut `normal` pour un message reçu, `low` sinon.
4. `fn::mail_push_record` note l'issue, et les numéros annoncés seulement si le service a accepté. 10 s au
   moins séparent deux envois au même appareil.

| Réponse | Suite |
| :--- | :--- |
| `429` | reprise après `Retry-After` |
| `5xx`, délai, réseau | reprise de 1 minute à 6 heures |
| `404`, `410` | abonnement détruit |
| autre refus, adresse interdite | repris ; le dixième de suite détruit l'abonnement |

**Panne d'un service.** Un refus n'est compté contre un abonnement que si le service a accepté un autre
envoi sous la même clé dans l'heure. Trois abonnements en échec sans un succès entre eux suspendent le
service : un essai par minute, rien d'effacé, sonde « dégradé ».

**Clé VAPID** : une par installation, créée par le premier nœud, rangée dans `lyxal_secrets`
(`mail/jmap/vapid`). Remplacée, elle détruit les abonnements faits avec l'ancienne, que les services push
n'accepteraient plus ; `sessionState` change, et les logiciels recréent.

**Révocation** : `auth.app_password.revoked` détruit aussitôt les abonnements du mot de passe. Ce
consommateur est inscrit dès que le nœud sert JMAP, même sans `push`, car un autre nœud peut l'avoir.

Essais : `tests/notifications.test.surql`, et `apps/lyxal-groupware/tests/it/jmap_push_subscription.rs`
(faux service push qui déchiffre ce qu'il reçoit). Mesures : `jmap_push_load_closed`, même dossier.

| Mesure (1 000 comptes, un abonnement chacun, base RocksDB, binaire optimisé, machine partagée à 4 cœurs, faux service push dans le même processus) | Résultat |
| :--- | :-: |
| Début de l'écriture → requête reçue, 50 comptes par seconde, p50 / p95 / max (objectif p95 2 s) | 217 / 626 / 1 065 ms |
| Écriture d'un compte pendant ces envois, p50 / p95 (24 / 49 ms sans abonnement) | 33 / 145 ms |
| 1 000 envois d'un coup, du premier au dernier | 7,8 s |
| Rien à dire, nœud / base (1,0 % / 16,2 % sans abonnement) | 1,0 % / 16,0 % d'un cœur |
| Balayage de 10 000 abonnements (chaque minute, par nœud), durée / processeur de la base | 1,7 s / 1,7 s |

Le balayage est le coût qui grandit avec l'installation : environ 3 % d'un cœur de la base par nœud pour
10 000 abonnements.

## Mesures (`scripts/bench/mailbox/bench_mail_module.py`)

Mesures du 21 novembre 2026, SurrealDB 3.3.4 en mémoire, machine de développement à 4 cœurs,
boîtes de 2 000 et 100 000 messages (`--delivery 100 --repeat 15 --fast-load` : boîte chargée par
écriture directe de la session système, gardes et compteurs compris), temps vus par le client
sur une connexion gardée ouverte, moteur de `lyxal_core` accéléré (décision P2), lectures par
plages d'identifiants bornées et règle de lecture par fiche allégée (décision P1). Les temps sous
la session système comprennent environ 20 ms d'authentification Basic par requête (`RETURN 1`),
ceux d'un membre moins de 1 ms (jeton). Seuils de la décision C5 (lot 0).

| Mesure (p50 / p95) | Membre, 2 000 | Membre, 100 000 | Système, 2 000 / 100 000 (p50) | Seuil C5 |
| :--- | :-: | :-: | :-: | :-: |
| Première page de 50 messages, par date | 51 / 52 ms | 54 / 67 ms | 49 / 51 ms | 100 ms : **tenu** |
| Page de 50 messages, par UID | 38 / 44 ms | 39 / 46 ms | 43 / 45 ms | 100 ms : **tenu** |
| Changements du compte (1 000 drapeaux, 200 effacements) | 69 / 70 ms | 73 / 80 ms | 62 / 62 ms | 100 ms : **tenu** |
| Changements d'un dossier | 73 / 74 ms | 76 / 78 ms | 63 / 64 ms | 100 ms : **tenu** |
| Plage de 1 000 UID | 489 / 565 ms | 504 / 547 ms | 193 / 223 ms | — |
| Changement de drapeau (`_flags_set`, un message) | 15 / 16 ms | 13 / 18 ms | — | 20 ms : **tenu** |
| Remise (`fn::mail_message_create`) | 28 / 31 ms, 35,6 par seconde | 28 / 35 ms, 34,4 par seconde | 45 / 44 ms (validation seule : 38 à 40 ms) | 300 par seconde : **non tenu** |

**Coût par fiche lue.** La règle de lecture des tables `mail_message` et `mail_tombstone` lit la session et son sujet par chemins et compare des champs recopiés sur la
fiche (`tenant`, `owner`) : environ 13 µs par fiche dans une clause `PERMISSIONS` (mesure isolée
sur 1 000 fiches), contre environ 360 µs pour `fn::mail_can` et 90 µs pour une fonction faite de
requêtes ; en situation, 1 200 changements coûtent environ 10 ms de plus à un membre qu'à la
session système. Les coûts ne dépendent pas de la taille de la boîte : une plage d'identifiants
bornée ne parcourt que les fiches qu'elle contient. Les fonctions publiques contrôlent en plus
`fn::mail_can` une fois par appel (dossier, compte ou message visé). Avant P1, une page de 50 sur
2 000 messages prenait 1 847 ms à un membre, et 1 200 changements 959 ms.

**Plage de 1 000 UID** : environ 0,3 ms de plus par fiche pour un membre que pour la session
système, non expliqué par la règle de lecture (13 µs) ; non analysé (aucun seuil C5).

**Contention du compteur de modifications du compte (décisions M6, P3)** : quatre clients qui
remettent en même temps dans un même compte (25 messages chacun), conflits de transaction
rejoués trois fois au plus : 101 à 115 conflits et 30 à 35 remises refusées pour 100, 34 à 36
remises par seconde au total, dans un dossier comme dans quatre, sur 2 000 comme sur 100 000
messages. Environ un tiers des remises restent refusées après trois rejeux : le compteur unique
du compte sérialise ses écritures. Repli du §19 du plan à décider sur cette mesure.

Cohérence vérifiée en fin de banc : compteurs du compte égaux aux messages, UID uniques dans le
dossier, clé de date de chaque message.

### Mesures d'IMAP, côté base (sous-lot 8b, `bench_mail_module.py --imap`)

Mesures du 30 novembre 2026, SurrealDB 3.3.4 en mémoire, machine de développement à 4 cœurs
partagés (banc et serveur sur la même machine), boîte de réception de 100 000 messages chargée
par `--fast-load`, temps vus par le client (connexion HTTP gardée ouverte). Objectifs : plan du
lot 8, §20 (côté base seulement ; mesures de bout en bout : « Mesures de bout en bout d'IMAP »).
Relevé du sous-lot 8e (même machine, même banc) entre parenthèses quand il diffère.

| Mesure | Membre | Session système | Objectif |
| :--- | -: | -: | :--- |
| `SELECT` : liste des UID, projection `uid`, 2 pages de 50 000 | 2 345 ms (8e : 2 327 ms) | 828 ms (8e : 875 ms) | ≤ 1,5 s : **non tenu** (membre) |
| `UID FETCH 1:* (UID FLAGS MODSEQ)` : projection `flags`, 20 pages de 5 000 | 3 790 ms (8e : 4 262 ms) | 2 766 ms (8e : 3 250 ms) | ≤ 10 s : **tenu** |
| `UID STORE n +FLAGS` (`_flags_set` par UID, p50 / p95) | 17 / 21 ms (8e : 13 / 16 ms) | — | ≤ 30 ms : **tenu** |
| `LIST` de 200 dossiers et de leurs abonnements (p50 / p95) | 33 / 39 ms (8e : 38 / 48 ms) | 34 / 43 ms (8e : 39 / 45 ms) | ≤ 50 ms : **tenu** (règle de lecture allégée, ci-dessous) |
| `SEARCH UNSEEN` sur 100 000 (2 fenêtres de 50 000 ; 8e : un appel par l'index `(dossier, seen)`, 66 667 trouvés) | 5 793 ms (8e : 2 514 ms) | 4 325 ms (8e : 561 ms) | ≤ 2 s : **non tenu** (membre, deux tiers non lus) |
| `SEARCH FROM "x"` sur 100 000 | 8 760 ms (8e : 9 325 ms) | 7 725 ms (8e : 8 099 ms) | ≤ 10 s : **tenu** |
| `SEARCH KEYWORD` sur 100 000 | 5 057 ms (8e : 5 670 ms) | 4 542 ms (8e : 3 982 ms) | — |
| `EXPUNGE` de 10 000 messages `\Deleted` dans 100 000 (20 lots de 500) | 61 159 ms (8e : 67 292 ms) | — | ≤ 30 s : **non tenu** |
| Plage de 1 000 UID, projections `uid` / `flags` / `summary` / `full` (p50) | 29 / 46 / 93 / 119 ms | 31 / 44 / 84 / 112 ms | — |

Compteurs `deleted_count`, `keywords` et abonnements égaux au contenu réel après les mesures.

**Écart membre / session système d'une plage de 1 000 UID (point du lot 4, §5.3 du plan) :
expliqué et levé.** La même plage lue directement coûte 19 ms à un membre et 29 ms à la session
système ; lue dans une fonction par une fermeture (`array::fold` de `fn::mail_message_uid_page`),
elle coûtait 307 ms au membre. Sous la session d'un membre, SurrealDB 3.3.4 évalue la règle de
lecture d'une fiche lue dans une fermeture sans le cache de la session : environ 0,3 ms par fiche
au lieu de 13 µs (les chemins `$auth.identity.state`… relus à chaque fiche ; une fermeture qui
évalue 1 000 fois ces seuls chemins coûte déjà 170 ms à un membre, 21 ms à la session système). `fn::mail_message_uid_page` lit désormais ses deux premières
fenêtres hors de toute fermeture : 20 ms au lieu de 307 ms ; le repli du §5.3 (session système)
n'est pas nécessaire. Reste l'écart de `SELECT` : 13 µs par fiche de règle de lecture, soit
environ 1,3 s pour 100 000 messages.

**Règle de lecture allégée sur `mail_mailbox` (§7.1).** Mesuré d'abord avec `fn::mail_can` par
fiche : `LIST` de 200 dossiers en 317 ms (dossiers 156 ms, abonnements 157 ms : l'existence de
chaque chemin abonné lit les dossiers). `mail_mailbox` reçoit donc `owner` et la règle de lecture
de `mail_message` (même texte, vérifié par le banc `plages`) : 33 ms. Cette règle ne lit pas le
niveau d'assurance exigé par la permission (`min_aal`) : toute fonction publique qui lit un
dossier, ses messages ou ses abonnements contrôle `fn::mail_can` une fois par appel (permission,
organisation, `min_aal`) avant de rendre quoi que ce soit (`MAIL_PERMISSION_DENIED`), vérifié par
`imap.test.surql` avec `min_aal: 2`.

**Recherche.** Évaluée d'abord message par message (pile dans une fermeture) : 110 µs par message
(`SEARCH UNSEEN` en 12,5 s). Elle est maintenant évaluée par ensembles d'UID sur toute la fenêtre
(filtres natifs `$rows[WHERE …]`, complément, union) : le temps restant est la lecture des fiches
(projection `search`, enveloppe comprise, environ 45 µs par message). `SEARCH UNSEEN` à 2 s
demandait une lecture par l'index `(dossier, seen)` pour les critères simples : faite au
sous-lot 8e (`fn::mail_search_indexed`) ; le temps restant est la règle de lecture des fiches
trouvées sous la session d'un membre (environ 35 µs par fiche trouvée ; 561 ms pour la session
système) : une boîte réelle, qui a peu de non lus, répond bien plus vite.

**Effacement.** La lecture des `\Deleted` passait par l'index `(dossier, uid)` à cause d'un tri
par UID (6 s par lot de 500, tout le dossier parcouru) ; sans tri, par l'index
`(dossier, deleted)`, elle ne coûte plus rien de notable. Reste l'effacement lui-même : environ
6 ms par message, aussi sous la session système et pour un `DELETE` direct de 500 messages
(2,9 s) — gardes et compteurs de chaque fiche (pierre tombale, compteurs du dossier
et du compte, lecteurs du contenu). Non tenu : à traiter avec le CTO (`ROADMAP.md`).

**Limite de SurrealDB 3.3.4 relevée.** `array::concat` refuse un résultat de plus de 1 Mio
(estimé), soit quelques dizaines de milliers d'éléments : une page de 50 000 UID passait par lui ;
l'opérateur `+` le remplace.

### Mesures du tri, des fils et de POP3, côté base (sous-lots 9d, 9e et 9f, `bench_mail_module.py`)

Sous-lot 9d (`--sort-thread --messages 100000 --repeat 3`, 2 décembre 2026 ; moteur en mémoire,
binaire 3.3.4, machine virtuelle de 4 cœurs partagée avec des compilations et des essais ;
médiane / 95e centile ; au nom du membre, comme la session IMAP ; projections de
`fn::mail_message_list` d'alors) :

| Mesure | Résultat |
| :--- | -: |
| Projection `sort` de tout le dossier (100 plages de 1 000) : part de la base de `SORT (DATE) UTF-8 ALL` | 6,3 / 6,6 s |
| Projection `thread` de tout le dossier : part de la base de `THREAD=REFERENCES UTF-8 ALL` | 6,5 / 6,5 s |
| Projections d'un message sur trois (34 listes de 1 000 UID) | `sort` 5,1 / 5,3 s ; `thread` 5,4 / 5,6 s |
| Recherche d'un critère vrai pour tout le dossier (`UNFLAGGED`, fenêtres de 50 000) : première étape d'un `SORT` qui n'est pas `ALL` | 8,9 / 9,0 s |
| Pour comparaison : `ORDER BY sent_at` par SurrealDB, tout le dossier, membre / système | 2,9 / 1,3 s ; avec index `(mailbox, sent_at)` : 2,7 / 1,0 s |
| Tri en Rust de 200 000 messages (essai `#[ignore]` `measure_sort_of_200_000_messages`, profil optimisé) | `DATE` 50 / 84 ms ; `SUBJECT REVERSE SIZE` 119 / 235 ms ; `FROM REVERSE DATE` 118 / 130 ms (clés construites comprises) |
| Fils en Rust de 100 000 messages (`measure_threads_of_100_000_messages`, profil optimisé) | `REFERENCES` 160 / 183 ms, `ORDEREDSUBJECT` 74 / 75 ms ; mémoire comptée 12,5 Mio |

La lecture des clés coûtait environ 63 µs par message par plage (153 µs par liste), le calcul en
Rust moins de 0,2 s ; une lecture directe de la même plage hors de `fn::mail_message_list`
coûtait deux fois moins (26 ms au lieu de 55 ms pour 1 000) : d'où la décision du CTO d'une
requête propre, faite au 9f.

Sous-lot 9f (`fn::mail_message_keys`, 3 décembre 2026, mêmes conditions : moteur en mémoire,
machine de 4 cœurs partagée avec une compilation optimisée ; médiane / 95e centile, au nom du
membre) :

| Mesure | 9d / 9e | 9f |
| :--- | -: | -: |
| Clés `sort` de tout le dossier de 100 000 messages | 6,3 / 6,6 s (100 appels) | **3,9 / 4,1 s** (20 appels de 5 000) |
| Clés `thread` de tout le dossier | 6,5 / 6,5 s | **4,0 / 4,2 s** |
| Clés `sort` d'un message sur cinq, épars (listes de 5 000 UID) | — (un sur trois : 5,1 s) | 2,8 / 3,0 s (20 000 messages, 4 appels) |
| Clés `thread` d'un message sur cinq | — (un sur trois : 5,4 s) | 3,0 / 3,7 s |
| Recherche `UNFLAGGED` de tout le dossier (inchangée) | 8,9 / 9,0 s | 7,1 / 7,3 s |
| Photographie POP3 de 50 000 messages (projection `size`) | 2 055 / 2 138 ms | **1 318 / 1 395 ms** |
| Projection `uid` de `SELECT`, pour comparaison | 1 553 / 1 766 ms | 1 313 / 1 459 ms |
| Fiche relue par `RETR` ; `\Seen` posé | 25 / 30 ; 29 / 39 ms | 9 / 12 ; 17 / 17 ms |

La part de la base de `SORT (DATE) UTF-8 ALL` (3,9 s) reste au-dessus de l'objectif de 3 s de
bout en bout ; celle de `THREAD=REFERENCES UTF-8 ALL` (4,0 s) et celle de `STAT` (1,3 s) sont
dans leurs objectifs (5 s et 2 s). Mesures de bout en bout : section suivante.

### Mesures de la remise (`tests/it/measures.rs`, `scripts/bench/delivery/`)

Mesures du 26 novembre 2026. Machine de développement à 4 cœurs, base et banc sur la même
machine ; deux séries par mesure (séparées par « ; »). Objectifs (décision P10) : une remise seule
en 42 ms au plus ; 80 remises par seconde sur 4 cœurs partagés, aucune refusée. La colonne
« Départ » est la révision `2ed5fbb33`, avant les corrections de performance.

Corrections en place :

* contrôle des paramètres des neuf fonctions du chemin de remise par
  `fn::validation_fields_execute` (les validateurs nommés seulement) ;
* éléments d'un lot de `fn::mail_delivery_commit` contrôlés par appels directs des primitives
  (`fn::mail_delivery_item_check`, `fn::validation_checks_report`), fichier et résumé de son
  bucket lus en un appel (`fn::storage_object_get` avec `with_bucket`) ;
* pool de connexions de la session système (`[database] connections`,
  `lyxal_surreal::SurrealPool`) ;
* compteurs de volume de `lyxal_storage` répartis sur 64 lignes, sans ordre des écritures de
  fichiers dans le nœud.

**Banc Rust** : binaire d'essai optimisé (`cargo test -p lyxal_mail --release --test it --
--ignored --nocapture --test-threads 1 measures`), messages de 10 Kio remis par
`MailIngest::receive` (la remise seule, **sans** le dialogue SMTP ni les contrôles
d'authenticité : voir « Mesures de la réception SMTP » ci-dessous), support disque. Serveur SurrealDB 3.3.4 en mémoire joint par
`ws://` (`LYXAL_SURREAL_WS_URL`, `LYXAL_SURREAL_USER`, `LYXAL_SURREAL_PASS`), pool de
`LYXAL_SURREAL_CONNECTIONS` connexions (8 ici ; une par défaut) ; sans ces variables, base
embarquée dans le processus (`mem://`).

| Mesure | Départ (une connexion) | Aujourd'hui (pool de 8) |
| :--- | :-: | :-: |
| Une remise, sans concurrence (moyenne de 300) | 96 ms : ouverture 9,0 ; fichier chiffré 38,4 ; inscription 48,2 | **36,7 ; 38,2 ms** |
| `FileKeys::seal` | 13,1 ms | 2,3 ms (p95 2,5) |
| 100 comptes d'une organisation, 50 clients, 3 000 remises | 11,8 par seconde | **108,7 ; 104,2 par seconde**, aucune refusée |
| 100 comptes de deux organisations, 50 clients, 3 000 remises | 11,5 par seconde | **103,0 ; 107,1 par seconde**, aucune refusée |
| Un compte, 20 clients, 1 000 remises | 10,9 par seconde | 61,1 ; 61,9 par seconde (lots de 14 au plus) |
| Deux nœuds simulés (deux services de remise sur la même base), un compte, 20 clients, 1 000 remises | — | 62,1 ; 56,4 par seconde ; 1 refusée sur 1 000, puis aucune |

Les objectifs sur 4 cœurs partagés sont tenus. Sur deux nœuds, les remises refusées
(`SURREAL_DATABASE_ERROR` : un conflit d'écriture qui survit aux rejeux) restent sous le seuil de
1 % de la décision S11 (la ligne en conflit n'a pas été cherchée) ; les conflits rejoués sont
ceux de la fiche du compte, écrite par les deux nœuds (décision M6). En fin de chaque mesure, les
compteurs de volume de chaque organisation sont égaux aux fiches (`fn::storage_usage_verify`).
La base embarquée du binaire d'essai est près de deux fois plus lente que le serveur (une remise :
70,6 ms contre 37 ms, mesure antérieure aux deux dernières corrections) : ses chiffres ne valent
pas pour une installation, qui joint un serveur.

**Banc SurrealQL** (`scripts/bench/delivery/bench_delivery.py`, temps de calcul de la base seule,
relevé dans le serveur, chaque appel public dans sa transaction ; départ : `--ref 2ed5fbb33`) :

| Appel d'une remise (moyenne de 100) | Départ | Aujourd'hui |
| :--- | :-: | :-: |
| `fn::mail_delivery_begin` | 6,4 ms | 3,9 ms |
| `fn::storage_object_begin` | 8,6 ms | 5,4 ms |
| `fn::secrets_tenant_key_ring` (lue par `FileKeys::seal`) | 11,4 ms | 2,1 ms |
| `fn::storage_object_commit` | 8,5 ms | 5,4 ms |
| `fn::mail_delivery_commit` (un message) | 39,7 ms | 15,4 ; 15,0 ms |
| **Total base** | **74,6 ms** | **31,9 ; 31,0 ms** |
| Par message, lot de 8 / 16 / 32, enveloppe de 3 destinataires | — | 10,7 / 9,9 / 10,1 ms ; 10,5 / 10,5 / 10,2 ms |
| Par message, lot de 8, enveloppe de 150 destinataires | — | 15,8 ; 17,0 ms |

| Remises par seconde, une connexion par client | 1 client | 2 | 4 | 8 | 16 |
| :--- | :-: | :-: | :-: | :-: | :-: |
| Une organisation par client, départ | 12,9 | 24,9 | 51,3 | 52,1 | 49,6 |
| Une organisation par client, aujourd'hui | 30,0 | 57,4 | 115,3 | 113,3 | 111,5 |
| Une seule organisation, départ | 13,2 | 19,3 | 24,0 | 21,0 | 17,2 |
| Une seule organisation, aujourd'hui | 30,1 | 58,9 | 111,5 | 107,0 | 105,2 |
| Une seule organisation, quota défini (`--quota`) | 26,7 | 49,6 | 106,1 | 101,9 | 99,7 |

Le banc ne rejoue pas une transaction refusée : 5, 34, 44 et 115 refusées à 2, 4, 8 et 16
clients dans une seule organisation (2,5 % à 4 clients ; 960 à 4 clients avant la répartition des
compteurs), autant avec un quota défini. Ce sont ces conflits que `lyxal_storage` rejoue (aucune
remise refusée au banc Rust).

Ce que montrent les mesures :

* **Le contrôle des paramètres pesait plus de la moitié d'une remise.** En SurrealDB 3.3, une
  définition de fonction est relue et réanalysée à chaque transaction, et une fonction qui ne
  fait que lire charge tout son graphe d'appels : `fn::validation_object_execute` fait charger
  les 177 validateurs du Core à chaque appel public (7 à 9 ms). Les autres fonctions publiques du
  courrier paient encore ce coût.
* **Une seule connexion ne se partage pas les cœurs du serveur** : ses requêtes s'entrelacent,
  mais le débit d'un nœud y reste proche d'une remise à la fois (29 par seconde). Avec le pool,
  les appels se répartissent sur les cœurs.
* **Compteurs de volume de `lyxal_storage`** : deux lignes par organisation faisaient passer une
  à une les écritures de fichiers d'une organisation (62 remises par seconde). Répartis sur 64
  lignes (`crates/lyxal_storage/README.md`, « Compteurs de volume »), une organisation va aussi
  vite que deux. Le quota de volume est contrôlé sur l'instantané de la transaction : deux
  écritures simultanées peuvent le dépasser ensemble de leur taille.
* **L'inscription reste le premier poste** (`fn::mail_delivery_commit`, 15 ms). Au banc Rust,
  l'allègement de l'inscription (3 ms) reste dans la dispersion d'une série à l'autre : les lots y
  sont petits. `MAX_BATCH` reste à 32 (décision P11).

**Clés « fichiers » (décision S13).** `FileKeys::seal` : 2,5 ms en moyenne sur le serveur (p95
2,9 ms ; 3,7 ms sur la base embarquée), `FileKeys::open` : 2,5 ms, presque entièrement la lecture
du trousseau en base (`fn::secrets_tenant_key_ring`) ; le scellement
pèse 7 % d'une remise. Avec le cache de `lyxal_secrets` (`FileKeys::with_cache`), une ouverture
coûte 0,01 ms (299 succès pour 300 appels) ; un scellement coûte toujours 2,4 ms, parce que la
règle du cache (ne jamais sceller par une clé qui n'est plus active) impose de relire le
trousseau. **Le cache ne réduit donc pas le coût d'une remise** ; il sert les lectures (lot 8).
Il est activé par l'hôte `lyxal-groupware`.

### Mesures de la réception SMTP (`tests/it/smtp_load.rs`)

Mesures du 26 novembre 2026, même machine (4 cœurs partagés par les clients SMTP, la session,
le service de remise et le serveur SurrealDB 3.3.4 en mémoire joint par `ws://`, pool de 8
connexions), binaire d'essai optimisé (`cargo test -p lyxal_mail --release --test it --
--ignored --nocapture --test-threads 1 smtp_load`). Chemin complet : dialogue SMTP sur une socket
locale (`EHLO` une fois par connexion, puis `MAIL FROM`, `RCPT TO` et `DATA` par message, sans
délai de Nagle comme dans l'hôte), contrôles SPF, DKIM, DMARC et nom inverse (résolveur
`StaticResolver` : aucun délai de réseau DNS), chaîne de remise sans antivirus, écriture chiffrée
sur disque, inscription ; messages de 10 Kio. Latence : de la fin des données (`CRLF.CRLF`) à la
réponse `250`. Objectifs (§10.5 du plan du lot 5) entre parenthèses.

| Mesure | Débit | Latence fin des données → `250` (p50 / p95) | Refus |
| :--- | :-: | :-: | :-: |
| Un client, un compte, 200 messages | 17,9 par seconde | 45,0 / 59,8 ms (p95 ≤ 100 ms : **tenu**) | 0 |
| Un compte, 20 clients, 1 000 messages | 58,6 par seconde (≥ 100 : **non tenu**) | 314,7 / 368,4 ms | 0 (objectif 0 : **tenu**) ; 103 lots, 12 au plus |
| 100 comptes, 50 clients, 3 000 messages | 88,6 par seconde (≥ 300 : **non tenu** ; ≥ 200 sur serveur : **non tenu**) | 458,0 / 842,0 ms | 0 ; aucun conflit rejoué |

Ce que montrent les mesures : la session ajoute environ 10 ms par message à la remise seule
(résolution du destinataire, lecture MIME, contrôles, en-têtes), et le débit reste celui de la
remise mesurée plus haut (105 remises par seconde sur ces 4 cœurs) : la base et l'écriture
chiffrée en sont le facteur limitant, partagé ici avec les clients. L'objectif de 300 remises par
seconde (seuil C5) n'est **pas** atteint sur cette machine ; il reste à mesurer sur la machine de
référence (base et hôte séparés, plus de cœurs), et les pistes déjà relevées (moins
d'allers-retours P8, scellement depuis le cache P7) attendent une décision (`ROADMAP.md`). Non
mesurés : deux nœuds par la session SMTP (mesurés par la remise seule, plus haut), 1 000
sessions ouvertes et lentes (mémoire), résolveur DNS réel, antivirus réel.

## État actuel : service Rust

| Élément | Rôle |
| :--- | :--- |
| `MailStore`, `models` | Un appel typé d'une ligne par fonction publique `fn::mail_*` (114 fonctions, `LyxalSurrealCall::call_fn`), paramètres `XxxParams` et résultats nommés (`SurrealValue`) ; la session du client détermine l'appelant ; réception : `models::{RecipientResolveParams, ResolvedRecipient, RecipientAccount, DeliveryBeginParams, DeliveryReservation, DeliveryCommitParams, DeliveryItem, DeliveryCommitResult, DeliveryItemResult, Reception}` ; liste de blocage : `BlockCreateParams`, `NetworkBlock`, `BlockReason`, `BlockListParams`, `BlockPage`, `BlockDeleteParams`, `BlockActiveParams`, `ActiveBlocks` |
| `MailIngest`, `Delivery`, `DeliveryFlags` | Dépôt d'un message brut par son titulaire (`APPEND` au lot 8) : mémoire réservée sur le budget des connexions (`MemoryBudget`, facultatif), lecture MIME par `lyxal_mail_proto` (`parse_deposit` : message sans aucun champ d'en-tête accepté s'il commence par une ligne vide, décision du CTO du 2026-12-03), `fn::mail_content_begin` sous la session de l'appelant, écriture chiffrée par `lyxal_storage` sous la session système de l'hôte dans le bucket chiffré `lyxal-mail` de l'organisation (créé à la première écriture, sur le support réglé par l'hôte, puis gardé en mémoire du nœud), `fn::mail_content_attach` (session système), `fn::mail_message_create` (appelant) ; écritures rejouées trois fois au plus sur conflit de transaction |
| `MailIngest::receive`, `ReceivedDelivery`, `DeliveryOutcome`, `delivery_key` | Remise d'un message reçu par SMTP à un compte, sous la session système, en quatre allers-retours au lieu de six : `fn::mail_delivery_begin` (un message déjà remis s'arrête là : `DeliveryOutcome::Duplicate`), écriture chiffrée du fichier, `fn::mail_delivery_commit` à son tour dans l'ordre du compte ; `delivery_key` : empreinte d'idempotence BLAKE3 (`lyxal_crypto`) de l'adresse inscrite, de l'expéditeur de l'enveloppe et des octets reçus (S8) ; l'élément refusé d'un lot (`MailError::Refused`) laisse son fichier supprimé |
| `AccountQueue`, `QueueStats`, `MAX_BATCH` | Ordre des inscriptions par compte dans le nœud (S11) : 1 024 compartiments, un tour d'écriture chacun ; les inscriptions d'un compte qui attendent déjà sont inscrites ensemble, 32 au plus par appel, sans délai ajouté ; lot refusé en entier (hors conflit rejoué) : repris élément par élément ; relevé des lots, conflits rejoués et lots repris |
| `MailContent`, `OpenedContent` | Lecture d'un message, entière ou par plage d'octets du message brut (une partie MIME par ses positions) : `fn::mail_content_open` contrôle les droits de l'appelant, `lyxal_storage` ne déchiffre que les segments de la plage ; un segment altéré met fin au flux par une erreur, jamais par une fin normale |
| `MailMaintenance`, `MaintenanceReport` | Un passage, interrompu entre deux appels à l'arrêt du serveur : `fn::mail_content_expire`, `fn::mail_tombstone_purge`, `fn::mail_delivery_purge`, `fn::mail_upload_purge`, `fn::mail_account_purge_step` par paquets ; exécutée par `lyxal_scheduler` (tâche `mail.maintenance` de l'hôte, toutes les 10 minutes) ; `with_file_keys` : après une rotation de la clé « fichiers », clés de recherche et clé de l'anti-spam rescellées (`keys_resealed`), puis ancienne clé libérée (`keys_released`) une heure au moins après son retrait |
| `DeliveryPipeline`, `ReceivedMessage`, `RecipientTarget`, `Screening`, `Screened`, `PipelineResult`, `AccountOutcome` | Chaîne de remise d'un message reçu (S9, S10), ordre fixé par le type (champs nommés `antivirus`, `spam`, `filters`, `index`, `encryption`) ; `deliver` = `screen` (étapes 1 à 4, une analyse) puis `deposit` (dépôt sans seconde analyse) : une analyse antivirus par message sur le clair avant tout dépôt (`ContentScanner` de `lyxal_storage` ; infecté : refus définitif, aucune quarantaine ; injoignable : refus temporaire ; sans antivirus : `not_scanned`), anti-spam vide jusqu'au sous-lot 11c (`not_scanned`), filtres (dossier « Junk » si la quarantaine DMARC est appliquée), index (termes calculés une fois, jetons de chaque compte écrits après son inscription, sous-lot 9b), puis dépôt chiffré par compte (`MailIngest::receive`), en parallèle ; un compte désigné par plusieurs destinataires (adresse et alias) n'est servi qu'une fois, sous la plus petite de ces adresses (empreinte d'idempotence indépendante de l'ordre des `RCPT TO`) ; réponse unique : tout inscrit (ou déjà inscrit) → accepté, un échec → refus temporaire (S8) |
| `SpamEngine`, `SpamSettings`, `SpamServices`, `SpamEvidence`, `SpamMetrics` | Étape anti-spam de la chaîne de remise (sous-lot 11c ; `DeliveryPipeline::with_spam`, sonde `MailHealthCheck::with_spam`), décrite au § « État actuel : anti-spam, étape de la remise » |
| `SpamLearning`, `SpamTrainer`, `SpamTrainWorker`, `TrainReport`, `RetrainReport` | Classifieur et apprentissage (sous-lot 11d) : ce que l'hôte remet au moteur, entraîneur du nœud (`SpamEngine::trainer`), son worker et ses bilans |
| `smtp::SmtpInboundHandler`, `SmtpConfig`, `SmtpServices` | Réception SMTP (`SessionHandler` de l'écoute `smtp`), décrite ci-dessous (« `lyxal_mail::smtp` ») |
| `smtp::BlockList`, `BlockRefreshWorker`, `Network`, `Offence` | Liste de blocage du nœud (S18) : réseaux de `mail_network_block` relus toutes les 30 s par le worker `lyxal_mail:mail.block_refresh` (criticité `Optional` ; un échec garde la dernière liste, compté), appliqués par l'hôte à l'acceptation ; bannissement d'une adresse (`/32`, `/64`) après 3 sessions fautives en 10 minutes (trop d'erreurs, recherche d'adresses, contrebande), écrit en base par `fn::mail_block_create` (durée calculée par la base) et appliqué aussitôt sur le nœud |
| `MailModule`, `MailHealthCheck`, `RequiredHost` | `LyxalModule` du module (descripteur égal au manifeste) ; sonde : réglages lisibles (sinon « malade »), support de stockage et service de clés des fichiers présents (sinon « dégradé »), antivirus de la chaîne joignable (`with_scanner`), DNS qui répond sur le nom témoin `smtp.hostname` (`with_dns_probe`, une requête par minute au plus ; une absence est une réponse, seule une panne dégrade), et, avec `with_required_host`, un nœud vivant de l'hôte requis (`RequiredHost` : `lyxal_server`, lu dans `runtime_node` par `PresenceStore`) vu depuis moins de `REQUIRED_HOST_ABSENCE_LIMIT` (10 minutes ; sinon « dégradé », « aucun nœud lyxal_server vivant… ») ; l'hôte la compose avec celle des écoutes (une sonde par module) |
| `MailboxGrant` | Preuve du contrôle du titulaire sur un dossier (`MailboxGrant::check` → `fn::mail_mailbox_scope`, au nom de l'utilisateur) : seule entrée des lectures faites ensuite sous la session système de l'hôte (index plein texte, `fn::mail_message_keys` par `MailboxGrant::keys`) |
| `AccountGrant` | Même preuve pour un compte entier (`AccountGrant::check` → `fn::mail_account_scope`), pour JMAP (sous-lot 12a) |
| `SearchIndex`, `SearchKeys`, `SearchTerms`, `SearchSettings`, `SearchIndexWorker`, `search::message_terms` | Index plein texte (sous-lots 9b et 9c) : clés de recherche, jetons, texte des pièces jointes, indexation à la remise et au dépôt, worker `lyxal_mail:mail.search_index` (rattrapage et réindexation), contrôle du titulaire puis lecture de l'index pour IMAP (« État actuel : index plein texte ») |
| `ReportIngest`, `ReportTarget`, `ReportOutcome`, `report::ReportLimits` | Rapports DMARC et TLS reçus (sous-lot 7a) : lecture, contrôle du domaine, inscription par lots, compteurs (« État actuel : rapports reçus ») ; wrappers `MailStore::report_*` et types `models::report` |
| `tls_policy::{TlsFailure, StsResolver, StsLookup, AppliedPolicy, PolicyFetcher, OutboundPolicyFetcher, StsRefresher, StsRefreshReport, StsCoverage}` | MTA-STS (sous-lot 7b) : types d'échec de la RFC 8460, découverte, lecture et cache des politiques, relecture de `mail.sts_refresh`, couverture des certificats pour la sonde (« État actuel : MTA-STS et collecte TLS ») ; wrappers `MailStore::sts_*` et types `models::sts` |
| `ReportLedger`, `ReportLedgerWorker`, `report::{TallyPolicy, Endpoints, LedgerFlush, LedgerStats}` | Registre des résultats TLS de l'envoi (sous-lot 7b) et DMARC de la réception (sous-lot 7c) du nœud et son worker `lyxal_mail:mail.report_ledger` ; wrappers `MailStore::report_tally_flush` et `report_tally_flush_dmarc` |
| `ReportSender`, `ReportIdentity`, `ReportPoster`, `OutboundReportPoster`, `ReportSendReport` | Rapports DMARC et TLS émis (sous-lot 7c) : passe de la tâche `mail.report_send`, identité de l'émetteur, remise HTTPS par `lyxal_outbound` ; wrappers `MailStore::report_due`, `report_rows_read`, `report_sent` |
| `MailError` | Code `MAIL_*` (dont `MAIL_MESSAGE_MALFORMED`, `MAIL_CONTENT_UNAVAILABLE` à réessayer, et `Refused` : code de l'élément refusé d'un lot de remise) ou `STORAGE_*` propagé ; `is_retryable()`, `is_business()` ; aucune adresse, aucun sujet, aucun contenu |

**Chiffrement obligatoire (décision M1).** Sans support de stockage ou sans clé maîtresse du
coffre-fort, rien n'est réservé ni écrit (`MAIL_CONTENT_UNAVAILABLE`, à réessayer) et aucun
message n'est lu ; jamais de repli en clair. Un bucket `lyxal-mail` trouvé en clair dans
l'organisation (créé par ailleurs avant la première remise : `lyxal_storage` n'en réserve pas le
nom) fait refuser chaque dépôt avant toute écriture (`MAIL_CONTENT_UNAVAILABLE`) jusqu'à ce que
l'administrateur le supprime ; le bucket est cherché sur toutes les pages de la liste des buckets
de l'organisation. Hiérarchie des clés : clé maîtresse du coffre-fort →
clé « fichiers » de l'organisation (`lyxal_secrets` ; cache des ouvertures de 60 s activé par
l'hôte, S13) → clé propre à chaque
message (scellée dans la fiche de `lyxal_storage`) → segments de 64 Kio du `.eml`. Un message
remis à plusieurs comptes a un contenu par compte (M14).

**Atomicité d'un dépôt en échec.** Aucun octet en clair n'est jamais rangé. Écriture du fichier
en échec : `lyxal_storage` retire ses octets et sa fiche. Lien refusé : le fichier, que rien ne
référence, est supprimé aussitôt. Inscription refusée : le contenu lié au fichier reste sans
lecteur et la maintenance le retire avec son fichier, dans la même transaction, à la fin de son
délai d'une heure (le fichier ne peut pas être supprimé avant : il est référencé par le contenu,
`STORAGE_OBJECT_IN_USE`). Une panne dont on ne sait pas si l'écriture a eu lieu ne fait rien
supprimer : la maintenance tranche. Les octets chiffrés d'un fichier supprimé et sa clé scellée
sont retirés par le nettoyage de `lyxal_storage` (tâche `storage.cleanup`, exécutée par
`lyxal-server` sur la base partagée).

**Deux hôtes sur la même base (exigence d'exploitation).** `lyxal-server` doit tourner à côté de
`lyxal-groupware` : ses tâches `storage.cleanup` (octets des messages effacés) et
`secrets.maintenance` (rotation des clés « fichiers », rescellement des clés des messages) ne
sont exécutées que par lui. Sans nœud `lyxal_server` vivant depuis plus de 10 minutes, la sonde
du courrier passe à « dégradé ». Le bucket `lyxal-mail` de chaque organisation est créé chiffré
et sans événements `storage.object.*` (`emit_events` faux, décision S14) ; sans clé maîtresse,
`lyxal-groupware` refuse de démarrer dès qu'un bucket chiffré existe
(`GROUPWARE_MASTER_KEY_MISSING`).

**Ordre des écritures dans le nœud (décision S11).** Le compteur de modifications reste par
compte (M6) : `AccountQueue` fait passer une à une les inscriptions d'un même compte et groupe
celles qui attendent, ce qui supprime les conflits entre remises d'un nœud. Les fichiers, eux,
s'écrivent sans ordre imposé par le nœud : les compteurs de volume de `lyxal_storage`
(`storage_usage`) sont répartis sur 64 lignes par organisation et par bucket, deux écritures
simultanées ne se heurtent que si elles tirent la même ligne, et `lyxal_storage` rejoue alors
l'ouverture ou la fin d'écriture (six essais au plus). Entre deux nœuds, les conflits sur la
fiche d'un compte restent rejoués par le service de remise.

**Projection d'un message lu** (`mime`). Enveloppe typée (date de l'en-tête `Date`, sujet,
adresses à plat avec leur groupe, `Message-ID`, `In-Reply-To`, `References`), structure MIME
rangée telle quelle (types, paramètres, disposition, nom, positions `header` / `body` / `end`,
tailles, lignes, parties ou message joint avec son enveloppe, la date brute), clés de fil et sujet
de base. Un message reçu se garde même hors norme : textes et listes plus longs que le schéma de
`mail_message` sont raccourcis (texte coupé à une limite de caractère, `References` réduit aux
1 000 plus récents) au lieu de faire refuser le message ; les entrées restent contrôlées par
`fn::mail_message_create` et `fn::mail_delivery_commit`.

Dépendances Rust : `lyxal_crypto` (DKIM, BLAKE3 de l'empreinte d'idempotence), `lyxal_mail_proto`,
`lyxal_runtime`, `lyxal_storage`, `lyxal_surreal`, `surrealdb`, `tokio`, `tokio-util`,
`async-trait`, `thiserror`, `tracing`, `bytes`, `futures`, `hickory-resolver`, `idna`, `psl`
(liste des suffixes publics, version figée) ; aucune crate cryptographique directe (le chiffrement
passe par `lyxal_storage` et `lyxal_secrets`).

Vérification : `cargo test -p lyxal_mail` (base embarquée, support disque, clé maîtresse
éphémère, jetons de session de test) : dépôt de bout en bout puis liste, lecture entière et
d'une partie déchiffrée, octets rangés chiffrés (`LXS1`), drapeaux, déplacement (même
`email_id`), effacement, maintenance qui retire le contenu et son fichier ; refus à réessayer
sans service de clés ou sans clé maîtresse (rien n'est réservé) ; message illisible refusé avant
toute réservation ; inscription refusée puis maintenance ; isolement entre membres et entre
organisations au travers des services (lecture, liste, dépôt) ; maintenance réservée à la
session système ; purge d'un compte supprimé avec ses contenus et fichiers ; sonde « dégradé »
sans nœud vivant de l'hôte requis au-delà de l'absence tolérée, saine dès qu'un nœud de cet hôte
(et non d'un autre) bat, de nouveau « dégradé » après son arrêt ; réception (`tests/it/reception.rs`) :
destinataire résolu, message remis chiffré puis lu par son titulaire, nouvel essai sans doublon
ni fichier, un événement sans adresse ni sujet, alias (un contenu et un événement par compte),
dossier « Junk », élément refusé pour quota à l'inscription (fichier supprimé, voisin inscrit),
100 remises de 20 clients simultanés dans un compte (UID de 1 à 100, compteurs exacts, aucun
conflit, moins d'appels que de messages), lot dont un élément sort du schéma (repris élément par
élément), purge des fiches d'idempotence, liste de blocage, attrape-tout et `postmaster` par les
appels typés. L'hôte
(`cargo test -p lyxal-groupware`, essai `mail_service`) : démarrage avec clé maîtresse et support
disque, sonde, dépôt et lecture par les services de l'hôte, maintenance exécutée par le
planificateur, planification non recréée au redémarrage, aucun événement `storage.object.*` ;
sans clé : sonde « dégradé », dépôt refusé à réessayer ; sans clé avec un bucket chiffré en
base : démarrage refusé (`GROUPWARE_MASTER_KEY_MISSING`).

## État actuel : `lyxal_mail::smtp` (réception SMTP)

`SmtpInboundHandler` sert l'écoute `protocol = "smtp"` de `lyxal-groupware` (port 25). L'hôte lui
remet `SmtpServices` : session système (`MailStore`), résolveur DNS du nœud (`HickoryResolver`,
un par nœud), chaîne de remise (`DeliveryPipeline`, antivirus de `[storage.antivirus]`), budget
mémoire des connexions, liste de blocage. Syntaxe : `lyxal_mail_proto::smtp`. Écrit pour Lyxal sur
le modèle de Stalwart (`smtp/inbound`) et de Mox (`smtpserver`), sans code repris (`SOURCES.md`).

| Étape | Comportement |
| :--- | :--- |
| Accueil | `220 <hostname> ESMTP` (aucun nom ni version de logiciel) ; nom inverse demandé aussitôt (contrôle avancé pendant que la session attend le client, aucune tâche hors de la session) |
| `EHLO` / `HELO` | Nom de domaine (converti en forme ASCII) ou adresse entre crochets, sinon `501 5.5.4` ; un nom qui ne correspond pas à l'adresse n'est jamais refusé ; SPF de l'identité HELO lancé ; extensions (S5) : `PIPELINING`, `SIZE`, `8BITMIME`, `SMTPUTF8`, `ENHANCEDSTATUSCODES`, `STARTTLS` (écoute `starttls`, une fois), `CHUNKING`, `REQUIRETLS` (session chiffrée seulement, sous-lot 7f) ; jamais `DSN`, `AUTH`, `BINARYMIME` |
| États (§7.1) | Avant `EHLO` : `EHLO`, `HELO`, `QUIT`, `NOOP`, `RSET`, `HELP` seulement (`503 5.5.1`) ; `VRFY` → `252 2.5.0` ; `EXPN`, `AUTH`, `LHLO`, `ETRN`, `ATRN`, `BURL` → `502 5.5.1` ; `MAIL` imbriqué, `RCPT` sans `MAIL` → `503 5.5.1` ; `DATA` sans destinataire → `554 5.5.1` |
| `STARTTLS` | `220 2.0.0` puis mise à niveau par l'hôte ; octets reçus derrière la commande : fermeture (injection) ; état remis à « Accueil » (RFC 3207 §4.2) |
| `MAIL FROM` | Paramètres DSN et `BODY=BINARYMIME` → `555 5.5.4` ; `REQUIRETLS` hors TLS → `530 5.7.10` ; `SIZE` au-delà de `max_message_bytes` → `552 5.3.4` ; `max_messages_per_session` atteint → `421 4.7.0` ; cadence par réseau (`messages_per_network_per_minute`, `/32`, `/26`, `/21`) → `450 4.7.1` ; SPF de `MAIL FROM` lancé |
| `RCPT TO` | `fn::mail_recipient_resolve` (domaine en forme ASCII, `idna`, S16) : domaine étranger, adresse littérale, route source → `550 5.7.1` (aucun relais) ; inconnu, partie locale UTF-8 → `550 5.1.1` ; désactivé → `550 5.2.1` ; quota plein → `452 4.2.2` ; `SIZE` au-delà de la taille de l'organisation → `552 5.3.4` ; `max_recipients` → `452 4.5.3` ; base indisponible → `451 4.3.0` ; à partir du 5ᵉ refus, chaque réponse retardée d'une seconde ; au 20ᵉ, `421 4.7.0`, fermeture et récidive comptée |
| `DATA` / `BDAT` | Données avant `354` → `554 5.5.0` et fermeture ; fin reconnue sur `CRLF.CRLF` seulement ; mémoire réservée par pas de 64 Kio (classe « réception SMTP » ; épuisée → `452 4.3.1`), gardée jusqu'à la réponse et agrandie, avant de la faire, pour la copie à ranger avec nos en-têtes ; au-delà de la taille, lecture jusqu'au bout sans garder les octets → `552 5.3.4` ; CR ou LF isolé (contrebande, S7) → `500 5.5.2`, session poursuivie, erreur et récidive comptées ; octet nul → `554 5.6.0` ; délai entre blocs `data_timeout_seconds`, débit minimal après 30 s |
| Contrôles du message | Lecture MIME (`554 5.6.0`) ; exactement un `From` (`550 5.6.0`) ; plus de 10 domaines d'auteur → `550 5.7.1` ; plus de 50 `Received` → `554 5.4.6` ; DKIM, DMARC (avec le SPF de `MAIL FROM`), nom inverse ; politique (S6) : DMARC `reject` → `550 5.7.1`, `quarantine` → « Junk », `temperror` avec `reject` → `451 4.7.5`, `dmarc_enforce = false` → résultat seulement ; jamais de refus sur SPF ou DKIM seuls |
| En-têtes ajoutés | `Return-Path`, `Received` (nom annoncé, nom inverse confirmé et valide seulement, adresse, notre nom, `ESMTP` / `ESMTPS` / `UTF8SMTP` / `UTF8SMTPS`, identifiant, version et suite TLS, date ; aucun destinataire), `Authentication-Results` sous l'`authserv-id` de l'installation (après retrait de ceux qui le portent) |
| Remise et réponse | `DeliveryPipeline` puis réponse unique : `250 2.0.0 Ok <identifiant>`, infecté `554 5.7.1`, message que nos en-têtes font passer au-delà de la taille de l'organisation `552 5.3.4`, échec partiel ou antivirus injoignable `451 4.3.0` (nouvel essai sans doublon, S8) |
| Fin de session | `QUIT` → `221 2.0.0` ; `max_errors` erreurs → `421 4.7.0` et récidive comptée ; attente d'une commande au-delà de `command_timeout_seconds` ou de `session_max_seconds` → `421 4.4.2` ; arrêt du nœud → `421 4.3.2` à la commande suivante |

Réglages (`SmtpConfig`, section `[smtp]` de l'hôte, décision S19) : `hostname` (obligatoire, nom
du nœud), `authserv_id` (obligatoire, `authserv-id` de nos `Authentication-Results` : nom de
l'installation, le même sur tous les nœuds ; décision 5 du sous-lot 7d),
`max_message_bytes` (50 Mio), `max_recipients` (100), `max_messages_per_session` (50),
`max_errors` (10), `max_line_bytes` (4 096), `command_timeout_seconds` (300),
`data_timeout_seconds` (180), `session_max_seconds` (1 800), `data_min_bytes_per_second`
(1 024), `messages_per_network_per_minute` (60, 180, 540), `dmarc_enforce` (vrai).

Journal : une ligne par transaction (identifiant de session, réseau masqué `/24` ou `/48`,
résultats SPF, DKIM, DMARC, nom inverse, nombre de destinataires, taille, décision, code) ; ni
adresse, ni sujet, ni contenu. Mesures (`SmtpInboundHandler::snapshot`, `/metrics` de l'hôte) :
sessions, messages acceptés, refusés par motif (relais, inconnu, désactivé, quota, taille, DMARC,
antivirus, contrebande, limites, illisible, politique, temporaire), destinataires acceptés et
refusés par motif, résultats SPF / DKIM / DMARC, remises dupliquées évitées, nombre et durée des
remises, lots, conflits rejoués et lots repris de l'ordre des inscriptions, requêtes et pannes
DNS, bannissements écrits, réseaux bloqués, relectures de la liste en échec. Les succès du cache
DNS ne sont pas mesurés (`hickory-resolver` ne les expose pas).

Vérification : `cargo test -p lyxal_mail` (`tests/it/smtp.rs`, dialogues scriptés sur une vraie
socket, base embarquée, `StaticResolver`) : réception de bout en bout (extensions annoncées,
en-têtes ajoutés, `Authentication-Results` forgé retiré, bourrage retiré, résultats de réception,
événement, mesures) ; conformité par commande et par état ; `PIPELINING` (réponses dans l'ordre,
groupe qui finit par `DATA`) et `BDAT` ; refus sans relais (domaine étranger, `%`, route source,
adresse littérale, UTF-8 avec et sans `SMTPUTF8`, `max_recipients`) ; variantes de contrebande et
données avant `354` ; usurpation (notre domaine en `p=reject` sans DKIM, DKIM valide d'un autre
domaine, plusieurs domaines dans un `From`, `From` multiple ou absent), quarantaine, boucle,
`dmarc_enforce = false` ; antivirus (EICAR refusé, injoignable → `451`) ; échec partiel → `451`
puis nouvel essai sans doublon, alias et adresse directe vers le même compte ; limites (taille,
messages par session, cadence) ; bannissement après trois sessions fautives, relu par un second
nœud ; recherche d'adresses ralentie puis fermée ; STARTTLS (injection refusée, état remis à
zéro, `ESMTPS` et `tls` dans le message rangé). Mesures de charge : « Mesures de la réception
SMTP » plus haut.

## État actuel : `lyxal_mail::submission` (dépôt authentifié, sous-lot 6e)

Décisions E14 à E17. Écoutes `protocol =
"submission"` de l'hôte : port 587 (STARTTLS exigé) et port 465 (TLS implicite, RFC 8314),
servies par `SubmissionHandler`. La session est celle de la réception (même machine d'états,
mêmes lectures de `DATA` et de `BDAT`, fins de ligne, budget mémoire, délais et limites de
session de `SmtpConfig`), dans son rôle « dépôt » :

| Étape | Règle | Réponses |
| :--- | :--- | :--- |
| `EHLO` | `AUTH PLAIN LOGIN` et `REQUIRETLS` annoncés **seulement sous TLS** ; `DSN` annoncé | |
| Avant TLS | `AUTH` et `MAIL` refusés | `530 5.7.0 Must issue a STARTTLS command first` |
| `AUTH PLAIN` / `LOGIN` | échange de `lyxal_mail_proto` ; mot de passe d'application vérifié par l'hôte (`lyxal_mail::login::MailAuthenticator`, commun au dépôt et à IMAP : service de `lyxal_auth`, droits recalculés par la base) ; protocole `smtp` permis au mot de passe et permission `mail.send` exigés | `235 2.7.0` ; faux, révoqué, sans `smtp` ou sans `mail.send` : `535 5.7.8` ; adresse bloquée par `lyxal_auth` : `421 4.7.0` ; base indisponible : `454 4.7.0` ; troisième échec : `421 4.7.0` et fermeture ; déjà authentifié : `503 5.5.1` |
| `MAIL FROM` | `AUTH` exigé ; `RET`, `ENVID`, `AUTH=` acceptés ; adresse contrôlée par `fn::mail_sender_check` **au nom de l'utilisateur** | `530 5.7.0 Authentication required` ; usurpation : `550 5.7.1 Sender address not allowed` |
| `RCPT TO` | domaine extérieur : aucune vérification ; domaine de l'installation : `fn::mail_recipient_resolve` (session système) ; `NOTIFY`, `ORCPT` gardés ; adresse littérale, route source, `postmaster` seul refusés | inconnu `550 5.1.1`, désactivé `550 5.2.1`, invalide `553 5.1.3`, au-delà de `smtp.max_recipients` `452 4.5.3` |
| Fin des données | lecture MIME ; exactement un `From`, un `Sender` au plus ; chaque adresse de `From`, `Sender`, `Resent-From`, `Resent-Sender` (10 au plus) contrôlée par `fn::mail_sender_check` ; antivirus ; `Received: from <EHLO> by <hostname> with ESMTPSA id <session>.<n>` **sans adresse IP ni compte** ; `Bcc` et `Resent-Bcc` retirés ; `Date` et `Message-ID: <UUID v7@hostname>` ajoutés s'ils manquent ; puis `MailIngest::queue_submission` | `250 2.0.0 Ok queued as <clé de l'envoi>` **après** l'inscription ; illisible `554 5.6.0` ; `From` absent, multiple ou sans adresse `550 5.6.0` ; usurpation `550 5.7.1` ; infecté `554 5.7.1` ; limite d'envoi `451 4.7.1` ; destinataires au-delà de la limite de l'organisation `550 5.5.3` ; taille `552 5.3.4` ; toute panne `451 4.3.0` |

`MailIngest::queue_submission` : `fn::mail_submission_begin` au nom de l'utilisateur, fichier
chiffré écrit par `lyxal_storage` (bucket `lyxal-mail` de l'organisation, créé s'il manque) et
`fn::mail_submission_commit` sous la session système ; écriture en échec ou clôture refusée :
envoi abandonné (`fn::mail_submission_abort`, compteurs rendus) et fichier supprimé ; panne dont
on ne sait pas si la clôture a eu lieu : rien n'est supprimé, la maintenance retire l'envoi
`pending` au bout d'une heure. La signature DKIM, l'adresse de retour et le préfixe sont posés
par le worker d'envoi à la première réservation (`fn::mail_queue_prepare`).

**Aucun bannissement réseau** sur le dépôt (ni pour les échecs d'authentification, ni pour les
autres fautes : un bureau entier partage souvent une adresse) ; la liste de blocage de
l'installation reste appliquée à l'acceptation, et `lyxal_auth` bloque l'adresse après trop
d'échecs de mots de passe d'application. Journal : une ligne par authentification (issue,
réseau masqué) et par dépôt (session, destinataires, taille, décision, code), sans identifiant,
mot de passe, adresse, sujet ni contenu. Mesures (`SubmissionHandler::snapshot`) : sessions,
messages mis en file et refusés par motif, destinataires, authentifications par issue
(`auth_refused.invalid`, `.forbidden`, `.locked`, `.unavailable`, `.malformed`), commandes
refusées avant TLS ou avant `AUTH`, usurpations refusées (`submission_spoofing`).

Essais : unitaires (adresses d'expéditeur, groupes, mots encodés, domaines Unicode, `Bcc`
retiré, `Date` et `Message-ID` ajoutés) ; dans l'hôte, sur de vraies sockets
(`apps/lyxal-groupware/tests/it/submission.rs`).

## État actuel : `lyxal_mail::login` et `lyxal_mail::imap` (lot 8)

Décisions du CTO I1 à I32 et réponses Q1 à Q6 (plan du lot 8, validé le 30 novembre 2026 et
supprimé après le lot ; son texte reste dans l'historique Git ; les commentaires du code citent
ses paragraphes, « plan du lot 8, §n »).

**Authentification commune** (`login`, décision I6) : `MailAuthenticator` (fourni par l'hôte :
mots de passe d'application de `lyxal_auth`), `MailUser` (store SurrealDB **au nom de
l'utilisateur**, jeton renouvelé), `LoginAttempt` (identifiants, adresse réelle, protocole, nom
du logiciel donné par `ID`), `LoginRefusal` (`invalid`, `forbidden`, `locked`, `unavailable`, `full` : plus de place sur le nœud) ;
permission exigée par protocole (`required_permission` : `mail.send` pour le dépôt,
`mail.mailbox.access` pour IMAP, POP3 et ManageSieve). Le protocole de la tentative est contrôlé
par `lyxal_auth` contre ceux choisis à la création du mot de passe d'application (`smtp` pour
le dépôt, `imap`, `pop3`, `managesieve`) ; l'hôte traduit ce refus, comme l'absence de
permission, en `forbidden` : même réponse qu'un mauvais mot de passe pour le client, mesures
`auth.forbidden` à part. Un authentificateur par hôte, partagé par les écoutes `submission`,
`imap`, `pop3` et `managesieve`.

**Session IMAP** (`ImapHandler`, écoutes `protocol = "imap"`, réglages `ImapConfig` de la section
`[imap]` de l'hôte) : IMAP4rev2 et IMAP4rev1 ; après authentification : `LITERAL-`, `ID`,
`ENABLE`, `IDLE`, `NAMESPACE`, `CHILDREN`, `UNSELECT`, `UIDPLUS`, `MOVE`, `ESEARCH`, `SEARCHRES`,
`WITHIN`, `BINARY`, `LIST-EXTENDED`, `LIST-STATUS`, `SPECIAL-USE`, `CREATE-SPECIAL-USE`,
`STATUS=SIZE`, `CONDSTORE`, `QRESYNC`, `QUOTA`, `QUOTA=RES-STORAGE`, `APPENDLIMIT=<n>`,
`UTF8=ACCEPT`, `OBJECTID` ; `SORT`, `SORT=DISPLAY`, `ESORT`, `THREAD=ORDEREDSUBJECT`,
`THREAD=REFERENCES` depuis le sous-lot 9d (§ « Tri et fils »). Non offerts : `ACL`
et dossiers partagés, `NOTIFY`, `METADATA`, `COMPRESS=DEFLATE`, `MULTIAPPEND`, `CATENATE`,
`PREVIEW`, `SCRAM`, `OAUTHBEARER`, `CONTEXT=SEARCH`, `CONTEXT=SORT`, `PARTIAL`.

| Commandes | Règles | Réponses notables |
| :--- | :--- | :--- |
| Avant TLS (port 143) | `LOGINDISABLED`, aucun `AUTH=` ; `STARTTLS`, `CAPABILITY`, `NOOP`, `LOGOUT`, `ID` ; entrée lue d'avance après `STARTTLS` : fermeture | `LOGIN`, `AUTHENTICATE` : `NO [PRIVACYREQUIRED]` |
| `LOGIN`, `AUTHENTICATE PLAIN` (SASL-IR ou continuation) | mot de passe d'application, `mail.mailbox.access` ; compte actif ; 20 connexions par compte et par nœud ; `APPENDLIMIT` = plus petite de `imap.max_append_bytes` et de la taille maximale de l'organisation | `OK [CAPABILITY …]` ; `NO [AUTHENTICATIONFAILED]` (faux, révoqué, sans permission ; `* BYE` au troisième) ; `NO [UNAVAILABLE]` (adresse bloquée par `lyxal_auth` : puis `* BYE` ; base indisponible ; compte désactivé) ; `NO [LIMIT]` puis `* BYE` (plafond du compte) |
| `ENABLE` | `IMAP4rev2`, `UTF8=ACCEPT`, `CONDSTORE`, `QRESYNC` (qui active aussi `CONDSTORE`) | `* ENABLED …` |
| `LIST` (LIST-EXTENDED, `RETURN (SUBSCRIBED CHILDREN SPECIAL-USE STATUS)`), `LSUB` | `fn::mail_mailbox_list` et `fn::mail_subscription_list` ; jokers en mémoire ; `\HasChildren`/`\HasNoChildren`, rôles, `\Subscribed`, `\NonExistent`, `CHILDINFO` ; jamais `\Noselect` hors LSUB | |
| `STATUS` | compteurs tenus, lus tels quels ; `HIGHESTMODSEQ` active `CONDSTORE` | `DELETED-STORAGE` : `BAD` |
| `CREATE` (CREATE-SPECIAL-USE), `RENAME`, `SUBSCRIBE`, `UNSUBSCRIBE` | nom mis en forme **NFC** (crate `unicode-normalization` ; `lyxal_core` n'a pas de primitive NFC), caractère de contrôle refusé ; parents créés par la base | `ALREADYEXISTS`, `USEATTR`, `LIMIT`, `CANNOT` (nom invalide, `RENAME INBOX`, X4) |
| `DELETE` | `INBOX` refusée, parent refusé ; dossier vidé par lots de 500 (`fn::mail_message_expunge` en mode `all`), puis supprimé ; dossier sélectionné : retour à l'état authentifié | `CANNOT`, `HASCHILDREN`, `NONEXISTENT` |
| `SELECT`, `EXAMINE` | UID du dossier par pages de 50 000 dans un `RoaringBitmap` (mémoire réservée sur le budget, 2 000 000 messages au plus) ; changements survenus pendant le chargement absorbés ; `FLAGS` et `PERMANENTFLAGS` avec les mots-clés en usage (`\*` retiré à la limite) ; rev2 : `LIST` et `OK [CLOSED]` (aussi en `QRESYNC`) ; rev1 : `RECENT 0` ; jamais `UNSEEN` (I16) ; `(CONDSTORE)` l'active ; `(QRESYNC (v m [uids [seq-match]]))` (après `ENABLE QRESYNC`, sinon `BAD` ; `seq-match-data` de longueurs différentes : `BAD`) : bonne `UIDVALIDITY` → `VANISHED (EARLIER)` des UID effacés depuis `m` puis `FETCH (UID FLAGS MODSEQ)` des modifiés, restreints aux UID connus ; pierres tombales purgées : UID connus (ou `1:UIDNEXT-1`) moins présents, puis tous les drapeaux | `OK [READ-WRITE]` / `[READ-ONLY]`, `MAILBOXID`, `HIGHESTMODSEQ` (en `CONDSTORE`) |
| `FETCH`, `UID FETCH` | lots de `imap.fetch_batch` (500 ; 1 000 au plus pour une liste d'UID épars) des projections `flags`, `summary` ou `full` ; `ENVELOPE` et `BODYSTRUCTURE` rebâtis depuis la base ; octets par plage du fichier chiffré, écrits en flux ; `HEADER.FIELDS` et `BINARY` dans une mémoire réservée (`imap.max_binary_bytes`) ; `\Seen` posé par lot et annoncé ; message effacé ailleurs : ignoré (UID) ou `OK [EXPUNGEISSUED]` ; segment altéré : connexion fermée | `NO [UNKNOWN-CTE]`, `BODY[n] NIL` (partie absente) ; `MODSEQ`, `CHANGEDSINCE m` (messages modifiés depuis, `MODSEQ` ajouté) et `VANISHED` (`UID FETCH`, `QRESYNC` exigé, sinon `BAD`) : `CONDSTORE` activé, `* OK [HIGHESTMODSEQ]` la première fois dans l'état sélectionné |
| `STORE` | lots de 500 par `{ mailbox, uids }` ; drapeaux rendus par la base, sans relecture ; `.SILENT` ; changements de la session jamais annoncés deux fois | `NO [LIMIT]` (mots-clés) ; `UNCHANGEDSINCE` : messages modifiés depuis laissés tels quels, `OK [MODIFIED …]` (UID, ou numéros pour `STORE`) ; en `CONDSTORE`, `MODSEQ` dans chaque `FETCH`, et `FETCH (UID MODSEQ)` même en `.SILENT` |
| `COPY`, `MOVE` | lots de 500 ; 100 000 messages au plus ; `COPY` en échec : copies effacées par leurs identifiants (compensation, I13) ; `MOVE` : chaque lot annoncé (`* OK [COPYUID …]` puis `EXPUNGE`), échec au milieu : lots faits gardés (I14) | `OK [COPYUID …]`, `TRYCREATE`, `CANNOT` (même dossier) |
| `EXPUNGE`, `UID EXPUNGE`, `CLOSE`, `UNSELECT` | `\Deleted` effacés par lots de 500, annoncés lot par lot | |
| `APPEND` | taille, quota restant et budget (classe « messages reçus ») contrôlés **avant** `+` ; `MailIngest::deliver` au nom de l'utilisateur ; **aucun antivirus** (I25) | `OK [APPENDUID …]`, `TOOBIG`, `OVERQUOTA`, `TRYCREATE`, `PARSE` |
| `NAMESPACE`, `GETQUOTA`, `GETQUOTAROOT`, `SETQUOTA` | espace personnel seul ; une racine `""` par compte, `STORAGE` | `SETQUOTA` : `NO [NOPERM]` |
| `IDLE` | états authentifié et sélectionné ; changements en attente annoncés, puis `+ idling` ; réveil par le hub des notifications (relecture si le numéro du compte dépasse celui de la vue, une par `imap.notify_coalesce_ms` au plus ; relecture en échec reprise de 250 ms en 250 ms doublés jusqu'à 8 s, la notification restant due jusqu'à ce que la vue soit à jour) ; signe de vie `* OK Still here` (`imap.idle_keepalive_seconds`) ; toutes les 30 s : jeton renouvelé, session révoquée → `* BYE`, et, sans requête `LIVE` active, `HIGHESTMODSEQ` du dossier relu ; `imap.idle_timeout_seconds` → `* BYE` ; compte dans la limite de connexions du compte | `DONE` : `OK` ; autre ligne : `BAD` |
| `SEARCH`, `UID SEARCH` | métadonnées en SurrealQL, texte dans des bornes (ci-dessous) ; `RETURN (MIN MAX COUNT ALL SAVE)` ; `$` dans toute commande ; `CHARSET` : `UTF-8`, `US-ASCII` et les jeux de `mail-parser` | `* SEARCH` (rev1), `* ESEARCH` (rev2 ou `RETURN`), `(MODSEQ n)` ; `NO [LIMIT]` au-delà des bornes ; `NO [BADCHARSET]` |
| `SORT`, `UID SORT`, `THREAD`, `UID THREAD` (sous-lot 9d) | recherche de `SEARCH` (index compris), puis clés lues au nom de l'utilisateur et tri ou fils calculés en Rust (ci-dessous) ; `CHARSET` exigé | `* SORT` (`(MODSEQ n)` avec un critère `MODSEQ`), `* ESEARCH` avec `RETURN` (`ESORT`), `* THREAD` en arbre ; `NO [LIMIT]` au-delà de `imap.sort_max_messages` (200 000) ou `imap.thread_max_messages` (100 000) |

Vue du dossier sélectionné (`selected`) : numéros de séquence par `rank` et `select` ;
relecture par `fn::mail_message_changes` à `NOOP`, `CHECK`, après chaque écriture de la session,
pendant la veille et à la fin de toute commande quand le hub a signalé un changement du compte
(annonces insérées avant la réponse étiquetée ; effacements purgés : relecture complète des UID) ;
`MODSEQ` joint aux drapeaux annoncés en `CONDSTORE`, `VANISHED` au lieu d'`EXPUNGE` en
`QRESYNC` ; règles de la RFC 9051 §7.5.1 (aucun
`EXPUNGE` pendant `FETCH`, `STORE`, `SEARCH`, `SORT`, `THREAD` non UID ; `EXISTS` jamais en
baisse sans `EXPUNGE`) ; dossier
sélectionné supprimé ailleurs : `* BYE`. Écritures rejouées sur conflit de transaction
(`imap.write_attempts`, 9 ; `lyxal_surreal::ConflictReplay`), comptées (`conflicts_replayed`,
`conflicts_refused`). Erreurs `MAIL_*` traduites code par code (`imap::errors`, plan §16.4) ; code
inattendu : `NO [SERVERBUG]` compté (`unexpected_codes`).

Bornes : celles de la syntaxe (plan §4.3) ; trois `BAD` consécutifs avant l'authentification ou
dix après ferment la connexion ; 60 s avant l'authentification, 30 min ensuite ; cadence de
2 000 commandes par minute et par compte (au-delà : commandes retardées, aucun refus). Journal :
une ligne par session (réseau masqué, durée, commandes, octets, issue), par authentification et
par commande lente, le nom de la commande au niveau `debug` ; ni adresse, ni identifiant, ni nom
de dossier, ni étiquette. Mesures (`ImapHandler::snapshot`) : sessions par état,
authentifications par issue, commandes par nom et par issue (et leur durée cumulée), octets,
messages lus, déposés, copiés, déplacés, effacés, conflits, commandes retardées, veilles en
cours (`sessions_idle`), fins de veille (`idle.timeouts`), relectures après notification et de
repli, relectures après notification en échec (`idle.refresh_failures` ; en veille, reprises après un délai ; sinon à la fin de la commande suivante) ; hub : `changes.notifications`, `changes.wakeups`, `changes.live_opened`,
`changes.live`, `changes.subscriptions`.

**Notifications** (décision I9) : la veille d'IMAP attend le hub de `lyxal_mail::changes`, décrit
dans « État actuel : temps réel JMAP ». Seul le numéro du compte la réveille, et chaque session
relit ses changements sous sa propre session (permissions complètes). Une écriture de la session
elle-même (numéro déjà couvert par sa vue) ne coûte aucune relecture ; sans requête `LIVE` active,
relecture de repli toutes les 30 s.

Mesures du sous-lot 8d (base embarquée, binaire d'essai non optimisé, machine partagée ; à
refaire sur la machine de référence) : remise → `* n EXISTS` en veille, même nœud, p50 0,15 s,
p95 0,16 à 0,2 s (objectif ≤ 1 s ; temps de la remise compris) ; dépôt sur un nœud → `EXISTS`
sur un autre nœud de la même base 0,3 s (objectif ≤ 2 s) ; rafale de 100 changements de
drapeaux par une autre session : une relecture par intervalle de 100 ms au plus ; conflits
(§10.5) : aucune écriture IMAP refusée, 3 rejeux, mais 6 remises par seconde seulement tenues
par le banc au lieu de 50 (`ROADMAP.md`).

**Recherche** (`imap::session::search`, décision I17, question Q5) : l'arbre des critères est
aplati en programme postfixe (piles bornées à 64, conjonctions regroupées par 31) et évalué par
`fn::mail_message_search` au nom de l'utilisateur, fenêtre par fenêtre (5 000 000
d'évaluations par appel au plus), borné aux UID de la vue et aux intervalles `UID` de premier
niveau ; `\Seen` et `\Deleted` (et leurs négations, seuls ou à deux) sont lus par les index
`(dossier, seen)` et `(dossier, deleted)` (`fn::mail_search_indexed`). Numéros de séquence
ramenés aux UID de leurs bornes ; `$` (`SEARCHRES`) gardé en UID dans la vue, vide à la
sélection, vidé par une recherche `SAVE` en échec ; `SAVE` avec `MIN` ou `MAX` seuls garde ces
messages (RFC 5182 §2.4) ; `RETURN (SAVE)` seul ne rend aucune réponse. Dates sans heure ni
fuseau prises à minuit UTC ; `SENTBEFORE`, `SENTON`, `SENTSINCE` comparés au jour de `Date` dans
le fuseau de l'en-tête (date ramenée à son heure locale par `sent_offset`, sous-lot 9d) ; `OLDER` / `YOUNGER` en secondes depuis maintenant ; `RECENT` et
`NEW` ne trouvent rien (I16). **Texte** (`BODY`, `TEXT`, `HEADER` d'un champ absent de
l'enveloppe rangée) : programme « relâché » (critère de texte vrai sous un nombre pair de `NOT`,
faux sinon) qui rend les candidats, puis lecture de chaque candidat par plage du fichier chiffré
(mémoire réservée sur le budget, un message à la fois) et comparaison par
`lyxal_mail_proto::mime::search` ; au-delà de `imap.search_content_max_messages` (2 000) ou
`imap.search_content_max_bytes` (256 Mio) candidats, `NO [LIMIT]` sans rien lire ; 0 : texte
toujours refusé (variante de Q5). Bornes du parcours : `imap.search_max_messages` (500 000) et
`imap.search_timeout_seconds` (30 s) ; une recherche ne rend jamais un résultat partiel. Mesures
`search.done`, `search.scanned`, `search.content_read`, `search.limited` ; aucun critère au
journal (essai `text_search_can_be_refused_entirely_and_criteria_never_reach_the_log`).
**Avec l'index plein texte** (sous-lot 9b, l'hôte le remet par `ImapServices::search`), le texte
est cherché par l'index et seuls les messages pas encore indexés sont lus (« État actuel : index
plein texte »).

### Tri et fils

Plan du lot 9, §5 (décision R6, question Q6), sous-lots 9d et 9f. `imap::session::sort`, écrit
pour Lyxal OS sans code repris ; syntaxe et réponses dans `lyxal_mail_proto::imap` (README de ce
crate).

* **Clés rangées** : à l'inscription (dépôt du titulaire `fn::mail_message_create`, remise du
  service `fn::mail_delivery_commit`), `lyxal_mail_proto` calcule les clés de tri
  (`mime::SortKeys` : partie locale en minuscules ASCII de la première adresse de `From`, `To`,
  `Cc` ; nom affiché sinon adresse, en minuscules, de `From` et `To` pour `SORT=DISPLAY` ;
  64 octets au plus ; première adresse : première entrée du champ comme dans l'`ENVELOPE`
  d'IMAP, début de groupe compris, sous-lot 9f), la marque de réponse ou de transfert du sujet
  (`subject_reply`) et le
  décalage horaire de `Date` (`sent_offset`, de −1 439 à 1 439 minutes ; gardé avec la date
  seulement) ; contrôlés par `lyxal_core` (64 caractères, entier borné ; rapport des primitives
  appelées directement pour la remise, décision P4), `READONLY` dans le schéma, recopiés par la
  copie et le déplacement. Sujet de base : la **seule règle de la RFC 5256 §2.1** (décision du
  CTO du 2026-12-03, question Q2), écrite dans `lyxal_mail_proto` : `Re:`, `Fw:`, `Fwd:` en
  casse indifférente, blocs `[…]` de tête, `(fwd)` final, enveloppes `[fwd: …]` imbriquées
  ouvertes une à une, blancs ; aucun autre préfixe n'est retiré (`AW:`, `SV:`, `Ad:` restent :
  `Ad: x` garde ce sujet, essai `base_subject_follows_rfc_5256_section_2_1`).
* **Recherche** : celle de `SEARCH` (`ImapSession::matching`), index plein texte compris, avec le
  seul contrôle `fn::mail_can` du titulaire avant toute lecture de l'index et les lectures de
  l'index par le seul chemin de la recherche (décisions du CTO après 9a) ; `ALL` seul : les
  messages connus de la vue, sans parcours. Au-delà de `imap.sort_max_messages` (200 000) ou
  `imap.thread_max_messages` (100 000) messages trouvés : `NO [LIMIT]` sans rien lire.
* **Clés lues** sous la session système de l'hôte, après un seul contrôle du titulaire par
  commande (`MailboxGrant::check` → `fn::mail_mailbox_scope` au nom de l'utilisateur ; décision
  du CTO du 2026-12-03, question Q3), par les projections `sort` et `thread` de
  `fn::mail_message_keys` (lecture propre, décision du CTO après le 9d, faite au 9f : sujet
  coupé à 256 caractères, premier `In-Reply-To`, 50 dernières `References`), 5 000 messages par
  appel : par plages d'au plus 5 000 messages connus quand les trouvés en font le quart au moins
  (une fiche lue par plage coûte environ quatre fois moins qu'une fiche lue par identifiant),
  par liste d'UID sinon ; plage qui rend plus que prévu (messages arrivés depuis la vue) : lue
  jusqu'au bout. Un seul `fn::mail_can` par appel, règle de lecture allégée par fiche ; seules
  les clés des critères demandés sont gardées, en mémoire réservée sur le budget du nœud (total
  demandé tenu à part de la réservation arrondie ; classe lecture ; manque : `NO [LIMIT]`).
  Messages effacés entre-temps : écartés.
* **Tri** (RFC 5256 §3, RFC 5957) hors de la boucle asynchrone : `ARRIVAL` (date interne),
  `DATE` (date de `Date`, date interne à défaut), `SIZE`, `SUBJECT`, `FROM`, `TO`, `CC`
  (`i;ascii-casemap` : lettres ramenées en majuscules, donc rangées avant `[` et `_`, sous-lot
  9f), `DISPLAYFROM`, `DISPLAYTO` (minuscules Unicode simples, décision du CTO) ; clé absente triée comme la chaîne vide ; `REVERSE` par
  critère ; égalité départagée par le numéro de séquence. `ESORT` (RFC 5267 §3) : `MIN` et
  `MAX` premier et dernier dans l'ordre du tri, `ALL` dans l'ordre du tri, `COUNT`, `SAVE`
  (garde l'ensemble trouvé, ou les seuls `MIN` / `MAX`, RFC 5182 §2.4 ; vidé par un tri `SAVE`
  refusé). `* SORT` sans `RETURN`, même en IMAP4rev2.
* **Fils** (`lyxal_mail_proto::imap::thread`, RFC 5256 §2.1 et §2.2, hors de la boucle
  asynchrone) : `ORDEREDSUBJECT` et `REFERENCES` (liens par `References`, à défaut le premier
  `In-Reply-To` ; boucles refusées ; `Message-ID` en double : message à part ; parents manquants
  gardés à la racine quand ils réunissent deux fils ou plus ; fils de même sujet de base réunis,
  une réponse devenant l'enfant de l'original), réponse `* THREAD` en arbre. Indépendants du fil
  rangé de JMAP (`THREADID`, décision M7, jamais fusionné) : les deux peuvent différer, comme
  chez Dovecot.
* **`ENVELOPE`** : date de `Date` écrite dans le fuseau de l'en-tête (`sent_offset`), en UTC
  sans décalage connu.
* **Bornes et mesures** : délai `imap.search_timeout_seconds` pour toute la commande ;
  `search.done`, `search.limited` et les commandes `SORT` / `THREAD` dans les mesures par
  commande ; aucun critère ni aucune clé au journal.

Essais : unitaires (clés, tri de la RFC 5256 §3, plan des lectures), `lyxal_mail_proto`
(analyseurs, réponses, algorithmes de fil sur les exemples de la RFC 5256 §4, boucles, doublons,
chaîne de 100 000 messages sans récursion) ; dialogues sur une vraie socket
(`tests/it/imap_sort.rs` : chaque critère, `REVERSE`, égalités, `UID SORT`, `CHARSET`, `ESORT`,
`SAVE` et `$`, `MODSEQ`, rev2, `SENTON` / `SENTBEFORE` / `SENTSINCE` et `ENVELOPE` dans le fuseau
de l'en-tête, bornes ; `tests/it/imap_thread.rs` : `REFERENCES` et `ORDEREDSUBJECT`, séquence et
`UID` après un effacement, critères ; `tests/it/imap_index.rs` : tri et fils par l'index plein
texte) ; banc `tests/tri.test.surql` (clés rangées, refusées, recopiées, immuables, projections,
droits, `SENT*` dans le fuseau de l'en-tête).

**Mots-clés nouveaux** : un mot-clé posé par cette session ou une autre est annoncé par
`* FLAGS` et `* OK [PERMANENTFLAGS]` avant la première réponse `FETCH` qui le porte.

Correctif du schéma fait en 8c : `mail_message.reception` est un **type d'objet littéral** (et
non plus un objet aux champs imbriqués définis) : SurrealDB 3.3.4 posait `reception: {}` sur un
message déposé à sa première mise à jour (drapeaux), illisible par le contrat Rust.

Essais : unitaires (vue, sections, en-têtes, décodage, motifs, réglages, erreurs) ; dialogues
scriptés sur une vraie socket (`tests/it/imap.rs` : TLS et STARTTLS d'essai, authentification,
dossiers, lecture, écritures, lots, remises et effacements concurrents ; `tests/it/imap_sync.rs` :
`CONDSTORE`, `QRESYNC` et son repli, `ENABLE`, veille, hub et repli sans requête `LIVE`, sonde,
temps simulé (signe de vie, fin de veille, révocation), deux nœuds sur une base, conflits) ; dans
l'hôte avec le vrai TLS, les vrais mots de passe d'application et le worker des notifications
(`apps/lyxal-groupware/tests/it/imap.rs`) ; recherche (`tests/it/imap_search.rs` : chaque
critère, texte décodé et chiffré au repos, `NOT` et `OR` mêlés, rev1 et rev2, `RETURN`, `SAVE`
et `$`, `CHARSET`, bornes, journal) ; banc `imap.test.surql` (lecture par index comprise).

### Conformité : `imaptest` et oracle `imap-codec` (sous-lots 8e et 9f, décision I27)

`scripts/conformance/imaptest.sh` (outil extérieur, hors CI : construit à des commits figés de
`dovecot/imaptest` et `dovecot/core`, `lyxal_mail_proto/SOURCES.md` §7) lance l'hôte complet
(`imaptest_server` de `apps/lyxal-groupware/tests/it/imaptest.rs` : base embarquée, stockage
chiffré, vrais mots de passe d'application, TLS implicite) puis `imaptest`. Passage à la main du
30 novembre 2026 (binaire d'essai non optimisé) :

* **Scripts de conformité** (72 scripts du dépôt d'`imaptest`, chacun lancé seul) : 32 sautés
  par `imaptest` faute de la capacité (`SORT`, `THREAD`, `ESORT`, `CATENATE`, `MULTIAPPEND`,
  `NOTIFY`, `CONTEXT=SEARCH`, `PARTIAL`, `UIDBATCHES`, `URLAUTH` : non annoncées, §3.3 du plan) ;
  1 écarté (`append-binary` : `imaptest` s'arrête sur un littéral dans une commande sans
  `LITERAL+`, Lyxal annonce `LITERAL-`, décision I4) ; **41 lancés, 33 sans échec, 554 commandes
  réussies sur 592**. Les 38 échecs restants sont tous des écarts voulus ou connus :
  * `\Recent` jamais posé (décision I16) : `select` (3), `copy` (4), `search-flags` (3) ;
  * `SENTBEFORE`, `SENTON`, `SENTSINCE` comparés à la date de `Date` ramenée en UTC, et non au
    jour écrit dans le fuseau de l'en-tête (RFC 9051 §6.4.4) : `search-date` (18) ; **corrigé au
    sous-lot 9d** (`sent_offset`), confirmé par `imaptest` au 9f ;
  * date d'`ENVELOPE` réécrite en UTC (le modèle du lot 4 range la date, pas le texte de
    l'en-tête) : `fetch-envelope` (1) ; **corrigé au sous-lot 9d** (date écrite dans le fuseau de
    l'en-tête), confirmé au 9f ;
  * dossier créé abonné (plan §7.2, comme Mox) : `listext` (5), `subscribe` (2) ;
  * `MOVE` vers le dossier sélectionné refusé (`NO [CANNOT]`, plan §10.2) : `move` (2).
  Corrigés pendant le passage : `* FLAGS` d'un mot-clé nouveau avant le `FETCH` qui le porte
  (`search-flags`), nom de dossier illisible en UTF-7 modifié (`atoms` : `NO` au lieu de `BAD`),
  `HEADER To ""` sur un message sans `To` (`search-addresses`), `MODSEQ` d'`ESEARCH` réduit aux
  messages rendus (`esearch-condstore`), connexions simultanées d'un même mot de passe
  d'application (`append` : `NO [UNAVAILABLE]`, conflit de transaction de `lyxal_auth`, vérification
  rejouée par l'hôte). Les écarts `SENT*` et date d'`ENVELOPE` sont corrigés au sous-lot 9d ;
  les scripts du tri et des fils, sautés au lot 8, sont lancés au 9f (ci-dessous).
* **Charge** (10 clients × 5 minutes, boîte de départ `dovecot-crlf`, un seul compte et un seul
  dossier) : **aucune erreur de protocole, aucune incohérence signalée par le suivi d'état
  d'`imaptest`** ; 2 écritures (un `STORE`, un `EXPUNGE`) sur 3 172 commandes rendues `NO [UNAVAILABLE]` après
  cinq rejeux (conflits du numéro de modification du compte, M6, sous dix écrivains d'un même
  dossier en binaire d'essai). Un premier passage avait relevé 147 `APPEND` en
  `NO [UNAVAILABLE]` (dépôt pas encore rejoué sur conflit) et 186 `FETCH` en
  `NO [EXPUNGEISSUED]` (message effacé entre sa fiche et son contenu) : corrigés (dépôt rejoué,
  décision I24 ; message ignoré ou `OK [EXPUNGEISSUED]`).

**Passage du 3 décembre 2026 (sous-lot 9f)**, avec `SORT`, `SORT=DISPLAY`, `ESORT`,
`THREAD=ORDEREDSUBJECT` et `THREAD=REFERENCES` annoncés (binaire d'essai non optimisé, mêmes
commits figés) :

* **Scripts de conformité** : 74 scripts au commit figé ; 10 sautés par `imaptest` faute de la
  capacité (`NOTIFY`, `CONTEXT=SEARCH` ×3, `PARTIAL` : `search-partial` et `sort-partial`,
  `UIDBATCHES` ×2, `URLAUTH` ×2) ; 13 écartés par le script avant lancement (littéral dans une
  commande, `LITERAL+` exigé par `imaptest`, Lyxal annonce `LITERAL-`, décision I4 :
  `append-binary`, `catenate` ×2, `fetch-binary-mime` ×3, `fetch-body*` ×5, `multiappend`,
  `urlauth-binary`) ; **51 lancés, 39 sans échec, 524 commandes réussies sur 559**. Scripts du
  tri, des fils et de la recherche sans échec : `sort-addresses`, `sort-date`, `sort-size`,
  `sort-display-from`, `sort-display-to`, `esort`, `thread`, `thread2` à `thread8`,
  `thread-orderedsubject2`, `esearch`, `esearch-condstore`, `search-date` (18 échecs au lot 8),
  `search-sets`, `search-size`, `fetch-envelope`. Les 35 échecs restants sont tous des écarts
  voulus ou connus :
  * `\Recent` jamais posé (décision I16) : `select` (3), `copy` (4), `search-flags` (3) ;
  * dossier créé abonné (plan du lot 8, §7.2) : `listext` (5), `subscribe` (2) ;
  * `MOVE` vers le dossier sélectionné refusé (`NO [CANNOT]`) : `move` (2) ;
  * sens « mots » de l'index (décision R3) : `SEARCH` d'un fragment pris au milieu d'un mot
    (`ser-fro`, `ealfro`, `eautiful worl`, `sdfghjk`…) : `search-addresses` (5), `search-body`
    (6), `search-header` (2) ;
  * message sans aucun champ d'en-tête refusé au dépôt (`NO [PARSE]`) : préparation de
    `sort-arrival`, `sort-subject` et `thread-orderedsubject` en échec (3) ; **levé après le
    passage** (décisions du CTO du 2026-12-03 : un tel message est accepté au dépôt `APPEND` du
    titulaire, question Q1 ; sujet de base selon la seule RFC 5256, question Q2, qui fait de
    `Ad: Re: Ad: Re: Ad: x` le sujet `AD: RE: AD: RE: AD: X` comme Dovecot) ; scripts rejoués
    le même jour après ces deux changements : `sort-arrival`, `sort-subject` et
    `thread-orderedsubject` **sans échec**, sans en-tête ajouté ; passage complet : **51 lancés,
    42 sans échec, 537 commandes réussies sur 569**, les 32 échecs restants étant ceux des
    points ci-dessus.
* **Corrigés pendant le passage** (sous-lot 9f) : clés de `FROM`, `TO`, `CC`, `DISPLAYFROM`,
  `DISPLAYTO` tirées de la **première entrée** du champ comme dans l'`ENVELOPE` d'IMAP (début de
  groupe : son nom ; boîte sans adresse : son nom affiché) au lieu de la première entrée qui
  porte une adresse (`sort-addresses`, `sort-display-from`) ; comparaison `i;ascii-casemap` en
  **majuscules** (RFC 4790 §9.2 : lettres rangées avant `[` et `_`, `sort-subject`) ;
  enveloppes `[fwd: …]` imbriquées ouvertes une à une (RFC 5256 §2.1, étape 6 répétée,
  `sort-subject`) ; commentaire seul dans un groupe écarté et route source obsolète rendue dans
  le champ `adl` d'`ENVELOPE` (`fetch-envelope`). Les clés de tri sont rangées à l'inscription :
  régime pré-production, aucune donnée à reprendre.
* **Charge avec la recherche, le tri et les fils mêlés** (`imaptest.sh stress-sort` : 10
  clients, `search=20 sort=20 thread=10` en plus des commandes par défaut, boîte de départ
  `dovecot-crlf`) : 4 min 20 s, puis arrêt d'`imaptest` sur sa propre limite (« Add support for
  sync literals » : une chaîne de recherche qui exige un littéral, sans `LITERAL+`). Aucune
  erreur de protocole ni incohérence de `SORT` ou `THREAD` signalée ; 8 réponses `SEARCH`
  signalées incomplètes (10 messages manquants), attendues du sens « mots » (R3) : `imaptest`
  cherche par `BODY`, `TEXT` et `SUBJECT` des fragments tirés au hasard au milieu des mots
  (`search.c`), sans que chaque cas ait été relu (le journal d'`imaptest` ne garde pas la
  commande) ; un `DELETE` rendu `NO [UNAVAILABLE]` après ses rejeux. Binaire d'essai non
  optimisé et machine de 4 cœurs : `SORT` 6,5 à 12 s, `THREAD` 5,5 à 7,2 s par commande en
  moyenne sous 10 clients (mesures en binaire optimisé : « Mesures de bout en bout du tri, des
  fils et de POP3 »).

**Passage du 1er janvier 2027 (sous-lot 12j)**, après JMAP : scripts identiques au passage précédent
(51 lancés, 42 sans échec, 537 commandes réussies sur 569). Charge (10 clients, 5 min 40 s, base
embarquée, machine partagée à 4 cœurs, charge moyenne 10 à 12) : aucune erreur de protocole. Les réponses
`NO [UNAVAILABLE]` viennent toutes d'un conflit de transaction dont les rejeux sont épuisés : l'hôte
journalise le code d'origine (`conflict=true`), et `conflicts_refused` en compte autant qu'`imaptest`
en reçoit.

| `imap.write_attempts` | Conflits rejoués | Refusés |
| :--- | :--- | :--- |
| 5, premier passage | 126 | 1 |
| 5, second passage | 95 | 1 |
| 9 (valeur par défaut) | 92 | 0 |

Oracle `imap-codec` (`lyxal_mail_proto/tools/imap_oracle/`, résultat dans le README de
`lyxal_mail_proto`) : 240 réponses relues sans erreur, 0 désaccord sur 60 commandes ; les
réponses de 13 extensions ne sont pas lues par `imap-codec` 1.0.0.

### Mesures de bout en bout d'IMAP (`tests/it/imap_load.rs`, sous-lot 8e)

Essai `#[ignore]` lancé à la main en binaire optimisé (`cargo test -p lyxal_mail --release --test
it -- --ignored --nocapture --test-threads 1 imap_load`), 30 novembre 2026 : base embarquée
(`mem://`), machine de développement à 4 cœurs partagés, clients et serveur dans le même
processus sur de vraies sockets locales, chaque connexion ouvrant son client SurrealDB au nom de
l'utilisateur. Boîte de réception de 100 000 messages chargée en écriture directe (un sur trois
lu), plus 20 messages réels de 10 Kio et un de 25 Mio déposés par le service (contenu chiffré),
200 dossiers. Objectifs : plan du lot 8, §20.

| Mesure | Relevé | Objectif |
| :--- | :--- | :--- |
| `LOGIN` → `OK` (session au nom de l'utilisateur), 50 mesures | p50 39 ms, p95 46 ms | p95 ≤ 50 ms : **tenu** |
| `SELECT` d'un dossier de 100 021 messages | p50 2,9 s, p95 3,0 s | p95 ≤ 1,5 s : **non tenu** |
| `UID FETCH 1:* (UID FLAGS MODSEQ)` | 5,4 s | ≤ 10 s : **tenu** |
| `UID FETCH` de 50 messages (métadonnées) | p50 12 ms, p95 31 ms | p95 ≤ 150 ms : **tenu** |
| `UID FETCH n BODY.PEEK[]` (10 Kio, chiffré) | p50 49 ms, p95 52 ms | p95 ≤ 30 ms : **non tenu** |
| `UID STORE n +FLAGS (\Seen)` | p50 41 ms, p95 52 ms | p95 ≤ 30 ms : **non tenu** |
| `LIST "" "*" RETURN (STATUS …)`, 200 dossiers et plus | p50 20 ms, p95 25 ms | p95 ≤ 100 ms : **tenu** |
| `SEARCH UNSEEN` (66 667 trouvés) | 3,2 s | ≤ 2 s : **non tenu** |
| `SEARCH UNSEEN UNDELETED` | 4,9 s | — |
| `SEARCH FROM "x"` (aucun index, enveloppe lue) | 15,1 s | ≤ 10 s : **non tenu** |
| `UID SEARCH UID n:* BODY` (texte de 21 messages, 25,2 Mio déchiffrés) | 1,2 s | — |
| 25 Mio lus par 50 sessions simultanées | 56,5 s ; pic du budget 4,9 Mio sur 512 Mio, rendu ensuite (0,1 Mio) | mémoire bornée : **tenu** |
| Dépôt → `* n EXISTS` en veille (même nœud, dépôt compris), 20 mesures | p50 179 ms, p95 218 ms | p95 ≤ 1 s : **tenu** |
| `EXPUNGE` de 10 000 messages `\Deleted` dans 100 000 | 102 s | ≤ 30 s : **non tenu** |
| 1 000 sessions en veille sur un nœud | budget réservé 125 Mio (24 % de 512 Mio) ; processeur au repos 0,4 % d'un cœur ; mémoire résidente sans hausse mesurable (mémoire déjà prise par les mesures précédentes) | — |

Les écarts suivent ceux de la base (« Mesures d'IMAP, côté base ») : règle de lecture des fiches
sous la session d'un membre (`SELECT`, `SEARCH`), gardes et compteurs de chaque effacement
(`EXPUNGE`, plus lent ici que côté base car la session annonce chaque `* n EXPUNGE` et met la
vue à jour), écriture d'un numéro de modification par compte (`STORE`), lecture d'une fiche de
contenu et déchiffrement (`BODY.PEEK[]`). Mesures à refaire sur la machine de référence avec un
serveur SurrealDB (`LYXAL_SURREAL_WS_URL`) ; décisions à prendre avec le CTO (`ROADMAP.md`).

### Mesures de bout en bout du tri, des fils et de POP3 (`tests/it/keys_load.rs`, sous-lot 9f)

Essai `#[ignore]` `keys_load` (3 décembre 2026 ; profil optimisé, base embarquée `mem://` dans
le même processus que les serveurs IMAP et POP3 et les clients scriptés, sur de vraies sockets
locales (TLS implicite pour IMAP, POP3 sans TLS) ; machine virtuelle de 4 cœurs ; sessions au nom de l'utilisateur ; trois mesures
par commande, cinq pour `STAT`, cent pour `RETR`) : boîte de réception de 100 000 messages à
clés de tri et fils variés, un sur trois lu ; boîte POP3 de 50 000 messages et 20 messages réels
de 10 Kio déposés par le service (contenu chiffré).

| Commande | Médiane / 95e centile | Objectif (plan §9.4) | Pic du budget mémoire |
| :--- | -: | :-: | -: |
| `SORT (DATE) UTF-8 ALL` | 4,6 / 4,9 s | ≤ 3 s : **non tenu** | 7,8 Mio |
| `SORT (SUBJECT REVERSE SIZE) UTF-8 ALL` | 5,1 / 5,1 s | — | 10,2 Mio |
| `SORT (DISPLAYFROM DATE) UTF-8 ALL` | 5,1 / 5,8 s | — | 10,6 Mio |
| `THREAD=REFERENCES UTF-8 ALL` | 5,7 / 5,8 s | ≤ 5 s : **non tenu** | 25,1 Mio |
| `THREAD=ORDEREDSUBJECT UTF-8 ALL` | 5,2 / 5,5 s | — | 25,1 Mio |
| `SORT (DATE) UTF-8 SEEN` (un sur trois, recherche comprise) | 6,6 / 6,7 s | — | 2,7 Mio |
| `THREAD=REFERENCES UTF-8 SEEN` | 7,0 / 7,2 s | — | 9,1 Mio |
| POP3 `PASS` puis `STAT`, 50 020 messages (photographie comprise) | 1,90 / 2,09 s | ≤ 2 s : tenu en médiane, dépassé de 5 % au 95e centile | — |
| POP3 `RETR` d'un message de 10 Kio | 65 / 89 ms (pire 123 ms) | p95 ≤ 60 ms : **non tenu** | — |

Lecture : la part de la base mesurée par le banc (3,9 s pour les clés du tri, 4,0 s pour celles
des fils, 1,3 s pour la photographie) domine ; le reste est l'appel du SDK et la conversion des
fiches dans le processus qui porte aussi la base, puis l'écriture de la réponse. La base
embarquée partage les quatre cœurs avec les serveurs et les clients : un serveur SurrealDB à
part (`LYXAL_SURREAL_WS_URL`) sur la machine de référence est la mesure qui fera foi (lot 21).
`RETR` : la fiche est relue en 9 ms (banc) ; le reste est la lecture du contenu chiffré par
`lyxal_storage` (fiche du fichier, clé scellée ouverte, déchiffrement par segments) et son
envoi bourré ligne à ligne, non détaillés ici. Points ouverts et pistes : `ROADMAP.md`.

### Index sur de vrais messages (`tests/it/index_load.rs`, sous-lot 9f)

Essai `#[ignore]` `index_load` (3 décembre 2026 ; profil optimisé, base embarquée `mem://` dans
le processus, machine virtuelle de 4 cœurs) sur un corpus réel : la boîte `dovecot-crlf` que
`scripts/conformance/imaptest.sh` télécharge et vérifie (3 240 messages de la liste de diffusion
de Dovecot, 10,1 Mio, 3,2 Kio en moyenne ; jamais versée dans le dépôt, seuls des nombres sont
affichés) :

| Mesure | Résultat | Objectif (plan §9.4) |
| :--- | -: | :-: |
| Dépôt par le service, sans index | 3 237 messages, 6 par seconde ; 3 refusés (sans en-tête, `MimeError::NoHeader`) | — |
| Rattrapage par le worker (un nœud, lots de 32) | 19 messages par seconde, 0 échec ; 98 pièces jointes lues, 456 non lues (types sans texte) | ≥ 100 par seconde : **non tenu** dans cette configuration |
| Jetons rangés | 1 017 par message, 16,9 Kio par message (5,3 fois le texte brut) | — |
| Dépôt avec indexation à la remise, comparé au dépôt sans index (200 dépôts chacun) | 231 / 335 ms contre 211 / 321 ms : écart de 14 ms au 95e centile | écart p95 ≤ 15 ms : tenu |
| `SEARCH BODY dovecot` (2 617 trouvés sur 3 237) | 201 / 243 ms | mot fréquent p95 ≤ 2 s : tenu (petit dossier) |
| `SEARCH BODY mailbox` (748), `quota` (186), `segfault` (26) | 73 / 80 ms ; 37 / 44 ms ; 22 / 38 ms | mot rare p95 ≤ 200 ms : tenu |

Place sur disque : non mesurée sur ce corpus (moteur en mémoire ; serveur RocksDB à part avec
`LYXAL_SURREAL_WS_URL` et `LYXAL_SURREAL_DATA_DIR`, non disponible dans ce conteneur) ; le
volume des jetons ci-dessus en donne l'ordre. Le débit du rattrapage est mesuré avec la base dans
le même processus que le worker, qui partagent les quatre cœurs ; à remesurer avec un serveur
SurrealDB à part sur la machine de référence (`ROADMAP.md`).

## État actuel : `lyxal_mail::pop3`

Plan du lot 9 (§6, décision R8, question Q8 ; validé par le CTO, sous-lots 9e et 9f). Session des écoutes `protocol = "pop3"` de `lyxal-groupware` (`Pop3Handler`, services
`Pop3Services` : lecture des messages et authentificateur commun ; réglages `Pop3Config` de la
section `[pop3]` de l'hôte), sur la syntaxe portée de Stalwart `pop3`
(`lyxal_mail_proto::pop3`). RFC 1939, 2449 (`CAPA`, codes de réponse), 2595 §4 (`STLS`), 3206,
5034 (`AUTH`), 6856 (`UTF8`).

| Commandes | Règles | Réponses notables |
| :--- | :--- | :--- |
| Avant TLS (port 110) | `CAPA` (`STLS`, `TOP`, `UIDL`, `RESP-CODES`, `AUTH-RESP-CODE`, `PIPELINING`, `UTF8` ; ni `USER` ni `SASL`), `STLS`, `UTF8`, `QUIT` ; entrée lue d'avance après `STLS` : fermeture | `USER`, `PASS`, `AUTH` : `-ERR [SYS/PERM] Authentication requires TLS.` |
| `USER` / `PASS`, `AUTH PLAIN` (réponse initiale ou continuation `+ `, `*` annule) | mot de passe d'application (`MailAuthenticator`, protocole `pop3` permis au mot de passe par `lyxal_auth`, permission `mail.mailbox.access`) ; compte actif ; 10 connexions par compte et par nœud ; `USER` jamais recopié dans la réponse ; `PASS` : tout le reste de la ligne ; `APOP` et les autres mécanismes non offerts | `+OK Mailbox ready, n messages (s octets).` ; `-ERR [AUTH]` (faux, révoqué, protocole non permis, sans permission, échange illisible ; fermeture au troisième) ; `-ERR [SYS/TEMP]` (adresse bloquée par `lyxal_auth` : puis fermeture ; base indisponible ; mémoire) ; `-ERR [SYS/PERM]` (compte désactivé) ; `-ERR [IN-USE]` puis fermeture (plafond du compte) |
| Photographie à l'authentification | dossier `INBOX` du compte ; un seul contrôle du titulaire (`MailboxGrant::check` → `fn::mail_mailbox_scope`, au nom de l'utilisateur), puis UID et tailles par la projection `size` de `fn::mail_message_keys` (lecture propre du sous-lot 9f) sous la session système de l'hôte (`Pop3Services::system` ; décision du CTO du 2026-12-03), pages de 50 000 ; `pop3.max_messages` (100 000) au plus, les plus anciens (plus petits UID) au-delà, compté (`mailboxes_truncated`) ; 13 octets par message réservés sur le budget du nœud (total tenu à part de la réservation arrondie à 64 Kio) ; UID hors bornes ou désordonné, taille négative, `UIDVALIDITY` hors bornes : refus net, jamais une photographie partielle | `-ERR [SYS/TEMP] Server memory exhausted, try again later.` |
| `STAT`, `LIST [n]`, `UIDL [n]` | messages non marqués par `DELE` ; listes écrites par morceaux de 64 Kio ; `UIDL` : `<UIDVALIDITY>.<UID>`, stable d'une session à l'autre et unique (RFC 1939 §7) ; `LIST` : taille rangée (`CRLF`, avant bourrage) | `-ERR No such message.`, `-ERR Message is marked as deleted.` |
| `RETR n`, `TOP n l` | fiche relue au nom de l'utilisateur (identifiant, `\Seen`) : effacée ailleurs, `-ERR Message no longer exists.` ; contenu ouvert (`fn::mail_content_open`, droits du titulaire) **avant** `\Seen` ; `RETR` pose `\Seen` (`pop3.mark_seen`, vrai par défaut ; écriture rejouée sur conflit) ; contenu chiffré lu **en flux**, points bourrés et LF isolés changés en CRLF à la volée, 256 Kio réservés le temps de l'envoi ; `TOP` : en-têtes, ligne vide, `l` lignes du corps, le reste jamais lu, jamais `\Seen` ; segment altéré, flux trop court ou trop long : connexion fermée au milieu de la réponse (jamais terminée par `.`) | `+OK <taille> octets` |
| `DELE n`, `RSET`, `NOOP` | marques en mémoire seulement | |
| `QUIT` | état d'autorisation : fermeture ; état de transaction : marqués effacés par lots de 500 (`fn::mail_message_flags_set` `$deleted` puis `fn::mail_message_expunge` `{ mailbox, uids }`, rejoués sur conflit ; un message effacé ailleurs est ignoré, un message non marqué jamais effacé) ; aucune autre fin de session (délai, coupure, arrêt du nœud, session révoquée) n'efface rien | `+OK Goodbye, n messages deleted.` ; `-ERR [SYS/TEMP] Some messages could not be deleted.` (les non effacés restent) |

Lignes : 512 octets au plus (`AUTH` et ligne SASL : 1 088), `CRLF` exigé ; ligne refusée :
`-ERR` à texte fixe, trois d'affilée avant l'authentification (dix après) ferment la session.
Délai d'inactivité de l'écoute (600 s, RFC 1939 §3) : `-ERR` puis fermeture sans effacement.
Commandes enchaînées (`PIPELINING`) lues une à une. Aucun verrou exclusif de la boîte (écart voulu
à la RFC 1939 §3, comme Stalwart et Dovecot `pop3_lock_session = no`) : IMAP et POP3 cohabitent,
la photographie et l'effacement par UID suffisent. `UTF8` (RFC 6856) : état d'autorisation
seulement ; les messages sont servis tels qu'ils sont rangés, avec ou sans `UTF8` (aucune
conversion vers ASCII). Toutes les lectures et écritures au nom de l'utilisateur (règle de
lecture par fiche, `fn::mail_can`), sauf la photographie, lue sous la session système après le
contrôle du titulaire.

Erreurs traduites code par code (`pop3::errors`) : `MAIL_MESSAGE_NOT_FOUND` → `-ERR` ;
`MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN`, `MAIL_ACCOUNT_DISABLED`,
`MAIL_ACCOUNT_DELETING` → `[SYS/PERM]` ; `MAIL_MAILBOX_NOT_FOUND`, `MAIL_ACCOUNT_NOT_FOUND`,
`MAIL_CONTENT_UNAVAILABLE`, `MAIL_CONTENT_NOT_FOUND` et toute panne passagère → `[SYS/TEMP]` ;
code inattendu → `-ERR [SYS/TEMP] Internal server error.`, compté (`unexpected_codes`) et
journalisé par son code. Aucun code d'erreur ni aucun événement propre ; la photographie lit la
projection `size` de `fn::mail_message_keys` (sous-lot 9f).

Journal : fin de session (session, réseau masqué, durée, commandes, octets, issue),
authentification (issue, échecs), commande lente (plus de 5 s), boîte coupée à
`pop3.max_messages` ; jamais d'adresse, d'identifiant, de compte ni de contenu. Mesures
(`Pop3Handler::snapshot`, `/metrics` de l'hôte) : sessions ouvertes et authentifiées,
authentifications par issue, plafond du compte, commandes par nom (`ok`, `err`, durée), octets,
messages lus (`RETR`), en-têtes lus (`TOP`), messages effacés, boîtes coupées, conflits rejoués et
refusés, codes inattendus.

Essais : unitaires (`pop3::{config,errors,metrics,session}`) ; `tests/it/pop3.rs` (dialogues sur
une vraie socket : capacités avant et après `STLS`, `STLS` avec entrée lue d'avance, `USER` /
`PASS` et `AUTH PLAIN` avec réponse initiale ou continuation, annulation, mécanisme inconnu,
trois échecs, permission absente ; `STAT`, `LIST`, `UIDL` stable entre deux sessions, `RETR`
bourré et `\Seen`, `TOP`, `DELE`, `RSET`, `QUIT` avec effacement, fermeture sans `QUIT` sans
effacement ; `pop3.mark_seen = false` ; effacement concurrent par la session IMAP ; plafond du
compte ; session révoquée à `QUIT` sans effacement ; lignes trop longues, sans CR, trois
erreurs ; commandes enchaînées ; message de 4 Mio lu en flux dans un budget de 2 Mio, budget
rendu ; budget trop petit pour la photographie) ; `tests/pop3.test.surql` ; hôte (`lyxal-groupware`,
écoutes `pop3` et `pop3s` en vrai TLS) ; clients indépendants et mesures de bout en bout
(sous-lot 9f, ci-dessous).

### Conformité : clients POP3 (sous-lot 9f)

`scripts/conformance/pop3.sh` (hors CI) lance l'hôte complet (`pop3test_server` de
`apps/lyxal-groupware/tests/it/pop3test.rs` : base embarquée, stockage chiffré, vrais mots de
passe d'application, écoutes `pop3` en `STLS` et `pop3s` en TLS implicite, certificat d'essai
vérifié par les clients) avec six messages (texte simple, lignes qui commencent par un point,
UTF-8 en 8 bits, pièce jointe MIME, lignes de 998 octets, message d'environ 1 Mio), puis :

1. `poplib` de Python 3.13 (`scripts/conformance/pop3_poplib.py`) : TLS implicite (`CAPA`,
   `USER` / `PASS`, `STAT`, `LIST`, `UIDL`, `RETR` de chaque message comparé **octet pour
   octet** au message remis, `TOP n 0` et `TOP n 2`, numéro absent, `DELE`, `RSET`, `NOOP`,
   `QUIT` sans effacement) ; port en clair puis `STLS` (`CAPA` avant et après, `USER` refusé
   avant TLS, `AUTH PLAIN` à réponse initiale, `UIDL` identique, `DELE 1`, `QUIT` qui efface) ;
   contrôle (`STAT`, `UIDL` sans le message effacé ; ligne terminée par LF seul refusée) ;
2. `fetchmail` 6.4.38 en TLS implicite avec `keep` (`UIDL`, `LIST`, `TOP n 99999999` pour ne
   pas marquer `\Seen`) : cinq messages relevés par un agent de remise et identiques aux
   messages remis (fins de ligne LF, comme fetchmail les remet) ;
3. `fetchmail` en `STLS` avec `fetchall` sans `keep` (`RETR`, `DELE`, `QUIT`) : cinq messages
   relevés, identiques, puis effacés ;
4. `poplib` : boîte vide.

**Passage du 3 décembre 2026 : aucun écart** (0 pour `poplib`, cinq messages sur cinq pour
chaque passage de `fetchmail`, boîte vide à la fin). `CRLF` strict (décision du CTO après le 9e)
confirmé avec ces deux logiciels, qui n'envoient que des lignes `CRLF`. `fetchmail` annonce
l'adresse de `via` comme nom du serveur : l'hôte lui sert son certificat par défaut, vérifié sous
son nom (`sslcommonname`). Autres logiciels (Thunderbird, Outlook, clients mobiles) : essais
réels du lot 22.

Mesures côté base (`bench_mail_module.py --pop3 --messages 50000 --repeat 3`, moteur en mémoire,
machine de 4 cœurs chargée par une compilation, au nom du membre, avant la lecture sous la
session système ; médiane / 95e centile) :
photographie de 50 000 messages 2 055 / 2 138 ms au 9e (projection `uid_size` de
`fn::mail_message_list`), **1 318 / 1 395 ms** au 9f (projection `size` de
`fn::mail_message_keys`) ; fiche relue par `RETR` 9 / 12 ms, `\Seen` posé 17 / 17 ms (9f).
Mesures de bout en bout (`STAT` ≤ 2 s, `RETR` de 10 Kio p95 ≤ 60 ms) : « Mesures de bout en bout
du tri, des fils et de POP3 ».

## État actuel : `lyxal_mail::managesieve` (sous-lot 10d du lot 10)

Plan du lot 10 (§4.6, décision V11, question Q7 ; validé par le CTO le 2026-12-03). Session des
écoutes `protocol = "managesieve"` de `lyxal-groupware` (`ManageSieveHandler`, services
`ManageSieveServices` : authentificateur commun ; réglages `ManageSieveConfig` de la section
`[managesieve]` de l'hôte), sur la syntaxe portée de Stalwart `managesieve`
(`lyxal_mail_proto::managesieve`). RFC 5804. Port 4190, `STARTTLS` seulement (pas de TLS
implicite). Toutes les opérations passent par les appels typés `fn::mail_sieve_*` du sous-lot 10b,
au nom de l'utilisateur.

| Commandes | Règles | Réponses notables |
| :--- | :--- | :--- |
| Accueil, `CAPABILITY` | `IMPLEMENTATION "Lyxal"`, `SIEVE` (extensions du profil `Profile::lyxal()`), `NOTIFY`, `VERSION "1.0"` ; `SASL "PLAIN"` sous TLS seulement ; `STARTTLS` avant TLS ; après l'authentification : `MAXREDIRECTS` (réglage de l'organisation) et `OWNER` | `OK "Lyxal ManageSieve ready."` |
| `STARTTLS` | capacités renvoyées après la poignée de main ; entrée lue d'avance : fermeture | `OK "Begin TLS negotiation now."`, `NO "STARTTLS not available."` |
| `AUTHENTICATE "PLAIN"` (réponse initiale ou continuation, `"*"` annule) | TLS exigé ; mot de passe d'application (`MailAuthenticator`, protocole `managesieve` permis au mot de passe par `lyxal_auth`, permission `mail.mailbox.access`, `required_permission`) ; compte actif ; réglages de l'organisation lus (`fn::mail_settings_get`) ; `managesieve.max_connections_per_account` (5) par compte et par nœud ; autres mécanismes non offerts | `OK "Authenticated."` ; `NO (ENCRYPT-NEEDED)` ; `NO "Authentication failed."` (fermeture au troisième) ; `BYE (TRYLATER)` (adresse bloquée, plafond du compte) ; `NO (TRYLATER)` (base indisponible) |
| `LISTSCRIPTS` | `fn::mail_sieve_script_list` (256 au plus, borne de `sieve_max_scripts`) ; script actif marqué `ACTIVE` | |
| `HAVESPACE`, `PUTSCRIPT`, `CHECKSCRIPT` | `fn::mail_sieve_script_space` ; texte UTF-8 exigé, compilé hors de la boucle asynchrone par l'interprète du sous-lot 10a (taille de l'organisation) ; erreur de compilation rendue par sa ligne ; `PUTSCRIPT` range le résumé du compilateur (`fn::mail_sieve_script_put`) ; redirection présente et redirections extérieures interdites par l'organisation : `OK (WARNINGS)` | `NO (QUOTA/MAXSIZE)`, `NO (QUOTA/MAXSCRIPTS)`, `NO (QUOTA)`, `NO "line N: …"` |
| `GETSCRIPT`, `SETACTIVE` (`""` désactive), `RENAMESCRIPT`, `DELETESCRIPT` | `SETACTIVE` : un seul appel `fn::mail_sieve_script_activate` par nom, sans lecture du texte (10e) ; autres : nom résolu par `fn::mail_sieve_script_get`, puis `_rename`, `_delete` ; noms sans la casse | `NO (NONEXISTENT)`, `NO (ALREADYEXISTS)`, `NO (ACTIVE)`, `NO (TRYLATER)` (conflit de version) |
| `NOOP [tag]`, `UNAUTHENTICATE`, `LOGOUT` | | `OK (TAG "t") "Done"`, `OK "Logout complete."` |

Lignes : 8 Kio au plus hors littéraux (4 Kio par commande avant l'authentification), 4 arguments.
Littéraux `{n+}` seulement : acceptés si `n` tient dans `sieve_max_script_bytes` de l'organisation
et si la mémoire est réservée sur le budget du nœud (rendue après la commande), sinon lus et jetés
puis `NO` (`TRYLATER` pour la mémoire) ; un littéral synchrone `{n}` ferme la session (`BYE`).
Commande refusée : `NO` à texte fixe, trois d'affilée avant l'authentification (dix après)
ferment la session. Délai d'inactivité de l'écoute : `BYE`. Arrêt du nœud :
`BYE (TRYLATER) "Server shutting down."`. Session révoquée : `BYE` à la commande suivante.
Rythme : `managesieve.commands_per_minute_per_account` (120) par compte, au-delà les commandes
sont retardées (`AccountLimits`), jamais refusées.

Erreurs traduites code par code (`managesieve::errors`) : `MAIL_SIEVE_SCRIPT_NOT_FOUND` →
`NONEXISTENT` ; `MAIL_SIEVE_SCRIPT_EXISTS` → `ALREADYEXISTS` ; `MAIL_SIEVE_SCRIPT_ACTIVE` →
`ACTIVE` ; `MAIL_SIEVE_SCRIPT_LIMIT` → `QUOTA/MAXSCRIPTS` ; `MAIL_SIEVE_SCRIPT_TOO_LARGE` →
`QUOTA/MAXSIZE` ; `MAIL_SIEVE_SPACE_EXCEEDED` → `QUOTA` ; `MAIL_SIEVE_NAME_INVALID`,
`MAIL_SIEVE_SCRIPT_INVALID`, `MAIL_PERMISSION_DENIED`, `MAIL_WRITE_FORBIDDEN`,
`MAIL_ACCOUNT_DISABLED`, `MAIL_ACCOUNT_DELETING` → `NO` ; `MAIL_SIEVE_VERSION_CONFLICT`,
`MAIL_ACCOUNT_NOT_FOUND` et toute panne passagère → `TRYLATER` ; code inattendu →
`NO (TRYLATER) "Internal server error."`, compté (`unexpected_codes`) et journalisé par son code.
Aucun code d'erreur ni aucun événement propre.

Journal : fin de session (session, réseau masqué, durée, commandes, octets, issue),
authentification (issue, échecs), commande lente (plus de 5 s) ; jamais d'adresse, d'identifiant,
de nom ni de texte de script. Mesures (`ManageSieveHandler::snapshot`, `/metrics` de l'hôte) :
sessions ouvertes et authentifiées, authentifications par issue, plafond du compte, commandes
retardées, commandes par nom (`ok`, `no`, durée), octets, scripts rangés, vérifiés, refusés,
activés, supprimés, littéraux refusés, codes inattendus.

Essais : unitaires (`managesieve::{config,errors,metrics,session}`) ; `tests/it/managesieve.rs`
(dialogues sur une vraie socket : capacités avant et après `STARTTLS`, authentification refusée
sans TLS, `PLAIN` à réponse initiale et en continuation, annulation, trois échecs ; chaque
commande et ses codes de réponse ; littéraux bornés par la taille de l'organisation, `{n}`
refusé ; plafond du compte et session révoquée) ; hôte (`lyxal-groupware`, écoute `managesieve`
en vrai `STARTTLS`). Clients indépendants : § « Conformité : clients ManageSieve » ci-dessous.

Mesures de bout en bout (`cargo test -p lyxal_mail --release --test it -- --ignored --nocapture
measures_managesieve` ; moteur en mémoire, 50 appels sous TLS ; médiane / 95e centile, passage
du 3 décembre 2026) : `PUTSCRIPT` d'un script de 64 Kio (977 règles, compilation comprise)
22 / 31 ms (cible du plan : 150 ms au 95e centile) ; `LISTSCRIPTS` de 32 scripts 8,5 / 8,9 ms
(cible : 20 ms) ; `SETACTIVE` 37 / 39 ms (cible : 30 ms, **non tenue**). Depuis le 10e,
`SETACTIVE` est un seul appel, activation par nom sans lecture du texte : environ 20 % de moins à
conditions égales, cible toujours non tenue (§ « Mesures de bout en bout du lot 10 »).

## Lot 7 : décisions du CTO et bilan

Plan du lot 7 (transport sûr et rapports) validé par le CTO le 5 décembre 2026, exécuté en six
sous-lots (7a rapports reçus, 7b MTA-STS et collecte TLS, 7c rapports émis, 7d ARC, 7e DANE à
l'envoi, 7f `REQUIRETLS`), avec une demande de fusion à part de `lyxal_crypto` (vérificateur
TLSA, W3), puis la conformité hors ligne et les mesures ; supprimé une fois exécuté (régime
pré-production, `.agents/AGENTS.md` §0.3, point 4 ; son texte reste dans l'historique Git). Ce
qui doit lui survivre est ici ; l'état de chaque partie est décrit par les sections « État
actuel : rapports reçus », « MTA-STS et collecte TLS », « rapports émis », « ARC »,
« REQUIRETLS » et « DANE à l'envoi », la syntaxe par le README de
[`lyxal_mail_proto`](../lyxal_mail_proto/README.md), le vérificateur TLSA par celui de
`lyxal_crypto` ; les points ouverts par la [`ROADMAP.md`](ROADMAP.md).

**Décisions du CTO du 2026-12-05 (W1 à W16, recommandations retenues)** :

| # | Question | Décision |
| :-: | :--- | :--- |
| W1 | Découpage | Six demandes de fusion dans l'ordre 7a, 7b, 7c, 7d, 7e, 7f ; ARC et `REQUIRETLS` retirables seuls |
| W2 | DNSSEC | Résolveur local qui valide (voie B : bit `AD` cru d'un résolveur en boucle locale ou désigné), désactivé par défaut ; sonde pour tout résolveur qui ne valide pas ; aucune validation DNSSEC dans Lyxal |
| W3 | Vérificateur DANE | Vérificateur TLSA dans `lyxal_crypto`, demande de fusion à part, écrit pour Lyxal depuis les RFC et Mox ; `rustls-webpki` en dépendance directe de `lyxal_crypto` seul |
| W4 | ARC | Aucune primitive nouvelle : primitives DKIM de `lyxal_crypto`, vecteurs d'essai et une phrase du contrat |
| W5 | Autorité de certification d'essai | Accordée dans `lyxal_crypto`, compilée dans les seuls essais ; **non écrite**, aucun essai ne l'exige (ci-dessous) |
| W6 | Politique MTA-STS de nos domaines | Servie par `lyxal-groupware` (écoute HTTPS dédiée `[mta_sts]`, une page) |
| W7 | Mode MTA-STS de nos domaines | Choisi par l'administrateur, domaine par domaine (`none`, puis `testing`, puis `enforce`), jamais automatiquement |
| W8 | Adresses de rapport | Deux par domaine (`dmarc-reports`, `tls-reports`, modifiables), lues et rangées en données, jamais déposées en boîte ; conflit refusé |
| W9 | Rapports émis | Au nom de l'installation, DMARC agrégés et TLS-RPT seulement, aucun rapport d'échec détaillé ; désactivés tant que `[reports]` n'est pas rempli |
| W10 | TLS-RPT par HTTPS | Fait par `lyxal_outbound` ; écriture d'issue inconnue jamais rejouée |
| W11 | Conservation | Rapports reçus 180 jours (30 à 400) ; comptes des rapports émis effacés 7 jours après l'envoi ; une minute de comptes au plus perdue par panne de nœud |
| W12 | Confiance ARC | Chaînes vérifiées et notées, transferts scellés ; dérogation DMARC pour une liste de scelleurs vide par défaut |
| W13 | `TLS-Required: No` | Honoré pour les seuls dépôts authentifiés, jamais pour un message transféré ; compté |
| W14 | DANE de nos serveurs | Reporté (lot 13, TLSA et DNSSEC dans `lyxal_infra`) |
| W15 | Lecture des rapports | Droit nouveau `mail.report.read`, donné aux administrateurs, attribuable seul |
| W16 | Cache des politiques MTA-STS | En base, partagé par les nœuds, plus un cache mémoire de 5 minutes |

**Décisions prises en cours d'exécution** (validées par le CTO : le 2026-12-05 pour 7a, le
2026-12-06 pour 7b, 7c, 7d et la demande W3, les 2026-12-06 et 2026-12-07 pour 7e et 7f ; par
délégation à partir de 7c). Celles qui expliquent le comportement actuel :

* **7a — rapports reçus** : clé d'idempotence BLAKE3 du domaine, de la sorte, de l'émetteur et
  de l'identifiant (index unique, fonction interne `fn::mail_report_key`) ; lecture interrompue
  reprise sans doublon (lignes à identifiant déterministe, `INSERT IGNORE`, `offset`) ; clôture
  qui exige toutes les lignes et recalcule les totaux ; limite quotidienne rendue comme l'état
  `limited` (aucun code `MAIL_REPORT_LIMIT_REACHED`) ; `250` à tout rapport écarté (illisible,
  étranger, en double, limité), `451 4.3.0` sur panne de la base seulement ; domaine de la
  politique égal à celui de l'adresse ou à un de ses sous-domaines ; `authenticated` = DMARC
  `pass` du message porteur ; lecture par `quick-xml` et `serde_json`, CRC-32 de gzip écrit en
  local, DEFLATE et ZIP de `extract` ; rapport reçu par la route locale traité comme au port
  25 ; `dns.publish.dmarc` portant `rua=` ou `ruf=` refusé au démarrage ; purge par
  `mail.maintenance`.
* **7b — MTA-STS** : `max_age` au-delà de 31 557 600 s rend la politique invalide ; mode `none`
  traité comme « pas de politique » ; tout échec de lecture par `lyxal_outbound` compté
  `sts-policy-fetch-error` (`sts-webpki-invalid` indiscernable) ; échec TLS sous `enforce`
  compté comme une réponse du serveur (destination non suspendue), `451 4.7.5` « MTA-STS: no
  MX with valid TLS » ; seules les connexions neuves comptées pour TLS-RPT ; refus de certificat
  classé dans l'hôte (`certificate-expired`, `certificate-host-mismatch`,
  `certificate-not-trusted`, `validation-failure`) ; réponses négatives gardées 5 minutes ;
  MTA-STS appliqué seulement sans relais, avec le TLS de l'hôte ; couverture de
  `mta-sts.<domaine>` par un certificat calculée en SurrealQL (`sts_uncovered`) ; sockets de
  `[mta_sts]` liées avant l'installation et remises à `runtime::start` ; tâche
  `mail.sts_refresh` inscrite sur chaque nœud.
* **7c — rapports émis** : écriture écrite pour Lyxal (sortie gzip déterministe), relue par les
  lecteurs du 7a ; clé du travail `<sorte>_<AAAAMMJJ>_<domaine>` ; deux destinations au plus ;
  adresse DMARC d'un autre domaine d'organisation servie seulement si le TXT
  `<domaine>._report._dmarc.<destination>` l'autorise ; suffixe `!<taille>` respecté ; 10 000
  lignes au plus (rapport tronqué et compté) ; `sent` dès une destination servie, `failed`
  repris d'heure en heure et clos au troisième essai ; HTTPS en un seul essai par passage ;
  origine d'envoi `report` (worker seul, expéditeur des modules d'un domaine actif, clé
  d'idempotence BLAKE3 sans domaine en clair, compteur `report_messages`, ni événement
  `mail.submission.*` ni avis) ; compte DMARC fait à la décision, avant son application (refus
  et quarantaine comptés), port 25 seulement, échec temporaire non compté ; `[reports]
  organization`, `contact`, `from` exigés quand `enabled`.
* **7d — ARC** : transferts et redirections préparés par le worker (plus au dépôt) ; aucune
  signature DKIM d'un transfert, l'ensemble ARC seul est ajouté ; scellement en `rsa-sha256`
  seulement, par la clé du domaine qui transfère, non scellé et compté sans clé ; `h=` de l'AMS :
  en-têtes de notre signature et `DKIM-Signature` présentes, jamais `ARC-*` ni
  `Authentication-Results` ; `ARC-Authentication-Results` écrit sous l'`authserv-id` de
  l'installation (`[smtp] authserv_id`, le même sur tous les nœuds), copies reçues à ce nom
  retirées (RFC 8601 §5) ; `cv=` `none` pour l'instance 1, `pass` seulement quand notre réception
  a écrit `arc=pass` ; aucune section `[arc]` de l'hôte, scelleurs de confiance dans
  `mail_settings` (`arc_trusted_sealers`, 50 au plus, cache de 60 s) ; dérogation au port 25
  seulement, avec `dmarc=pass` et `header.from` égal dans l'AAR du dernier scelleur, raison
  `local_policy` au rapport DMARC émis ; vérification de 20 s au plus, toute anomalie rend
  `fail`.
* **Demande `lyxal_crypto` (W3)** : aucune reprise de session TLS en mode `Dane` ;
  `tls_peer_info` prend le mode par référence et revérifie la chaîne ; DANE-EE d'abord, puis
  DANE-TA ; ancre DANE-TA désignée par son certificat entier acceptée même non envoyée, avec sa
  contrainte `pathLenConstraint` appliquée (lecture DER bornée dans le crate) ; noms de
  référence pour DANE-TA seulement ; usages PKIX et valeurs inconnues inutilisables ;
  `rustls-webpki` interdit en dépendance directe hors de `lyxal_crypto`.
* **7e — DANE** : lectures validées par le bit `AD` du résolveur local, sans cache propre
  (`NameServerPool` de `hickory`), réponse tronquée ou `SERVFAIL` = échec temporaire ;
  `trust_ad` exige des serveurs explicites en boucle locale ou dans `trusted_ad_servers` ;
  sonde sur le `SOA` de la racine toutes les 10 minutes, DANE suspendu hors de `validating` ;
  TLSA tous inutilisables : `STARTTLS` exigé sans authentification, jamais de repli en clair
  (`tlsa-invalid`) ; lecture validée en échec : MX écarté (`dnssec-invalid`), `451 4.7.5` si
  aucun MX n'est joint ; DANE prime sur MTA-STS, MX par MX ; `CNAME` signé vers une zone non
  signée : TLSA au seul nom du MX ; noms de référence DANE-TA : base TLSA, nom du MX, domaine et
  domaine développé (4 au plus) ; identifiant des politiques `tlsa` de TLS-RPT tiré par BLAKE3.
* **7f — `REQUIRETLS`** : annoncé en dernier mot-clé sur une session chiffrée seulement ;
  paramètre hors TLS refusé `530 5.7.10` ; `TLS-Required: No` honoré pour un seul champ de valeur
  `No`, jamais sous `REQUIRETLS` ; le drapeau suit les transferts, redirections, réponses
  d'absence et avis ; envoi seulement vers un MX au nom validé (lecture des MX signée avec DANE
  actif, ou politique MTA-STS `enforce` ou `testing`), en TLS vérifié, vers un serveur qui
  l'annonce ; `451 4.7.30` ou `4.7.10`, puis `5.7.30` ou `5.7.10` à l'expiration ; expéditeur
  vide en TLS vérifié sans exiger l'annonce ; avis en `RET=HDRS` forcé ; `TLS-Required: No` hors
  des rapports TLS émis.

**Clôture du lot (conformité, mesures, documents)** — décisions hors plan (corrections, écarts
déclarés, compteurs `mail.reports_sent`, W5 non écrite) validées par le CTO le 2026-12-07
(délégation) :

* **Cas de Mox transposés** (commit figé `b32f0de`, MIT) : syntaxes MTA-STS, TLS-RPT et
  rapports DMARC dans `lyxal_mail_proto` (`tests/mox_conformance.rs`, README de ce crate,
  « Conformité du lot 7 ») ; lecture HTTPS des politiques (`mtasts_test.go`, `TestFetch`) et
  DNS de DANE (`dane_test.go`, `TestDial`) ici (`tests/it/mox.rs`). Écarts corrigés, chacun avec
  un essai en échec avant la correction : grammaires des TXT `_mta-sts` et `_smtp._tls`
  (`lyxal_mail_proto::tls_policy` : extension vide, `;;`, `rua` répétés réunis, URI contrôlés).
  Écarts déclarés : `404` du serveur de politique compté `sts-policy-fetch-error` (Mox : « pas
  de politique » ; même effet à l'envoi) ; TLSA non signés rendus `NoRecords` (Mox : erreur) ;
  usages PKIX écartés (Mox les essaie contre les autorités du système).
* **Suite de validation ARC de ValiMail** (licence MIT vérifiée, commit `f137dcb`, 171 cas,
  `tests/it/arc_suite.rs`) : 169 cas conformes après une correction — une
  `ARC-Message-Signature` qui couvre `ARC-Seal` dans son `h=` est désormais refusée (RFC 8617
  §4.1.2, cas `ams_fields_h_includes_as`, acceptée avant). Deux écarts déclarés à la suite,
  écrite sur le brouillon : `c=` absent lu `simple/simple` (valeur par défaut de DKIM, RFC 6376
  §3.5, reprise par RFC 8617 §4.1.2 ; la suite attend `relaxed/relaxed`) et `h=` vide refusé (la
  grammaire de DKIM exige un nom). `ARC-Authentication-Results` couvert par une AMS reste admis à
  la vérification (tous les messages de la suite le font).
* **Oracle `mail-auth` pour ARC : non pris** : `scripts/ci/check_crypto_dependencies.py`
  l'interdit en dépendance de tout paquet du workspace, essais compris ; l'oracle hors du
  workspace `tools/dkim_oracle/` n'est pas étendu à ARC (`ROADMAP.md`).
* **W5 non écrite** : aucun essai ne l'exige. Les succès DANE-TA s'essaient par une ancre
  publiée dans l'enregistrement, les poignées de main `WebPki` par une autorité d'essai interne
  aux essais unitaires de `lyxal_crypto`, les succès MTA-STS et `REQUIRETLS` de ce crate par le
  faux TLS du banc (qui reçoit la vérification demandée) ; une autorité publique ajouterait de
  la surface au contrat figé de `lyxal_crypto` sans essai nouveau.
* **Mesures des rapports émis** (`/metrics` de `lyxal-groupware`, section `mail.reports_sent`,
  reportée du 7c) : cumuls par nœud de `ReportSender::snapshot` (passages, passages en erreur,
  travaux, remis, sans destination, en échec, tronqués, messages, envois HTTPS), sans domaine ni
  adresse.
* **Écart relevé par les mesures** : rapport émis d'exactement 10 000 lignes déclaré tronqué
  (corrigé, ci-dessous) ; deux objectifs de durée non tenus (ci-dessous).
* **Essais réels** (P11, P12) : non faits, inscrits à la feuille de route (lot 22).

### Mesures du lot 7 (`tests/it/measures_reports.rs`)

Passage du 7 décembre 2026, machine virtuelle partagée de 4 cœurs (Xeon 2,1 GHz, 15 Gio), base
embarquée `mem://` dans le processus, profil optimisé, essais `#[ignore]` lancés un à un (`cargo
test -p lyxal_mail --release --test it -- --ignored --nocapture --test-threads 1
measures_lot7`) ; remesure sur la machine de référence du CTO à faire avec les autres objectifs
(`ROADMAP.md`).

| Mesure | Objectif du plan | Résultat | Tenu ? |
| :--- | :--- | :--- | :-: |
| Surcoût d'un envoi quand la politique MTA-STS est en cache | ≤ 1 ms | cache mémoire du nœud : p99 0,2 µs (10 000 lectures) ; mémoire du nœud vide, politique lue dans le cache partagé en base après le TXT : p50 4,4 ms, p95 5,9 ms (300 lectures ; une fois par domaine et par nœud toutes les 5 minutes) | oui (cache du nœud) ; cache partagé au-delà |
| Construction d'une configuration TLS DANE (deux TLSA) | ≤ 100 µs | p50 0,4 µs, p99 0,6 µs, max 22 µs (`WebPki` en référence : p50 0,9 µs) | oui |
| Collecte DMARC à la réception | ≤ 20 µs par message, sans base | 0,51 µs par message (clé et politique construites comprises, 200 000 messages sur 1 000 clés), aucun accès à la base | oui |
| Écriture d'un lot de 500 comptes (`fn::mail_report_tally_flush`) | ≤ 250 ms | DMARC : p50 2,4 s, p95 2,5 s ; TLS : p50 1,4 s, p95 1,6 s (10 lots de chaque ; avant le contrôle par `fn::validation_checks_report` : 9,2 s et 4,0 s) | **non** |
| Lecture d'un rapport DMARC de 10 000 lignes (gzip, 67 Kio) et inscription | ≤ 3 s, mémoire ≤ 64 Mio | 55 à 59 s (trois passages ; avant : 140 à 144 s) ; pointe de mémoire résidente + 39 à + 89 Mio (première passe, base embarquée vide qui se remplit ; + 39 à + 48 Mio ensuite) | **non** (durée) ; non à la première passe (mémoire) |
| Composition d'un rapport de 10 000 lignes | ≤ 2 s | document XML, gzip et message : p50 36 ms ; de bout en bout (comptes relus en 10 pages, composé, déposé dans la file) : 1,1 s | oui |

**Cause des deux objectifs manqués** (profil par étape sur un serveur `surreal` 3.3.4 en
mémoire, environ 2,7 fois plus rapide que la base embarquée du banc ; un lot de 500) :

| Étape | Avant | Après |
| :--- | --: | --: |
| `fn::mail_report_rows` (DMARC) : contrôle des paramètres | 30 ms | 30 ms |
| contrôle des 500 lignes | 1 930 ms | 730 ms |
| construction des fiches | 790 ms | 80 ms |
| écriture (`INSERT IGNORE`, garde `fn::mail_write_refusal`, assertions du schéma, 3 index, vérification) | 310 ms | 310 ms |
| total | 2 950 ms | 1 090 ms |
| `fn::mail_report_tally_flush` DMARC : contrôle des comptes | 1 940 ms | 610 ms |
| total DMARC | 3 670 ms | 890 ms |
| `fn::mail_report_tally_flush` TLS : contrôle des comptes | 1 030 ms | 380 ms |
| total TLS | 1 770 ms | 530 à 680 ms |

Décision du CTO du 2026-12-07 (délégation), appliquée : lignes de `mail_report_row` et comptes
du registre contrôlés par les primitives de `lyxal_core` appelées directement, un appel par
champ, et rapport par `fn::validation_checks_report` (éléments d'un lot du worker, §5.7.8 des
règles ; mêmes rapports `valid`, `value`, `by_field` qu'avant, vérifiés sur une centaine de
cas). Coût restant réduit dans les règles : résultats des primitives rangés dans des `LET` avant
d'être remis au rapport (un appel imbriqué dans les arguments d'une fonction coûte deux fois
plus), lot parcouru par `array::map` sans lecture indexée ni grande variable dans les fermetures
(chaque lecture recopiait le lot), champs communs des fiches construits une fois, registre écrit
en un seul `INSERT … ON DUPLICATE KEY UPDATE` et politiques des travaux indexées par jour et
domaine au lieu d'un filtre par travail. Aucun contrôle de champ retiré.

Coût restant, hors d'atteinte des objectifs sur cette machine : le contrôle d'une ligne DMARC
(environ 15 appels de primitives à 0,03 à 0,05 ms et un rapport à 0,08 ms, soit 1,5 ms par
ligne) et l'écriture d'une ligne (garde, assertions et index : environ 0,6 ms par ligne), soit
environ 2 ms par ligne au serveur et 5,5 ms dans la base embarquée. L'écriture seule de
10 000 lignes dépasse déjà 3 s. Effet en service : un rapport reçu de 10 000 lignes tient la
session SMTP environ une minute (les gros fournisseurs envoient des rapports bien plus petits) ;
une écriture du registre par minute de plus de quelques lots déborde sur la minute suivante
sans perte (lots rejoués sans double compte). Suite à décider (`ROADMAP.md`).

**Écart corrigé par les mesures** : un rapport émis d'exactement 10 000 lignes était déclaré
tronqué (`truncated`) parce que `fn::mail_report_rows_read` rend une page suivante dès qu'une page
est pleine ; une ligne de plus est désormais lue pour décider (`ReportSender`, `src/report/send.rs`)
; l'essai de bout en bout `measures_lot7_large_dmarc_report_composed` échouait avant.

**Possibilités SurrealDB évaluées** (checklist §13 des standards ; mesurées pour le plan sur le
binaire `surreal` 3.3.4, base en mémoire, 5 décembre 2026) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Vue calculée (`DEFINE TABLE … AS SELECT … GROUP BY`) pour les comptes des rapports à émettre | **non retenue** (mesurée) : 2,3 % des `CREATE` refusés pour conflit avec 20 écrivains sur un même groupe ; un refus ferait échouer une remise. Registre par nœud à la place |
| `UPSERT … SET n += 1` par message | **non retenu** (mesuré) : 4,7 % refusés pour conflit avec 20 écrivains sur une même clé ; écriture par lots d'un nœud, une transaction par minute |
| Vue calculée pour le résumé des rapports reçus | **non retenue** : totaux `messages` et `failures` tenus par `fn::mail_report_close`, lecture par l'index `(domain, day)` |
| Index unique (idempotence d'un rapport reçu) | **utilisé** : clé BLAKE3 `report_key` en un seul champ |
| Identifiants composés lisibles (`⟨<sorte>_<jour>_<…>⟩`) | **utilisés** pour les comptes, les travaux et les lots : écriture et lecture directes, plages par jour |
| Champ calculé (`VALUE`) | **utilisé** : `day` de `mail_report` et `mail_report_row` |
| Tables de relation rapport → lignes | **non retenues** : lien `record<mail_report>` et index ; aucun parcours de graphe |
| Recherche plein texte, `HNSW` | **non retenus** : rien à chercher en texte libre |
| `LIVE SELECT` (cache MTA-STS, scelleurs de confiance) | **non retenu** : caches mémoire de 5 minutes et de 60 s ; une politique change rarement |
| `CHANGEFEED` / `SHOW CHANGES` | **non retenu** : rapports immuables une fois clos |
| Séquences (`DEFINE SEQUENCE`) | **non retenues** : UUID v7 et rangs calculés par le lot |
| Index `COUNT` | **non retenu** : limite quotidienne lue par l'index `(domain, day)` |
| Événements (`DEFINE EVENT`) | **utilisés** : gardes et `mail.report.received` |
| Permissions par table, règle de lecture par fiche | **utilisées** ; écritures réservées vérifiées sous une identité non autorisée (`MAIL_WRITE_FORBIDDEN`) |
| `DEFINE ACCESS` | **non retenu** : sessions existantes |
| Transactions | **utilisées** : lot de comptes et identifiant de lot ; clôture d'un rapport et événement |
| `FLEXIBLE` / objets imbriqués | **objets fermés** (politique, résultats d'authentification, détails d'échec bornés) ; aucun `FLEXIBLE` |

## Lot 10 : décisions du CTO et bilan

Plan du lot 10 (Sieve, ManageSieve, réponse d'absence) validé par le CTO le 3 décembre 2026,
exécuté en cinq sous-lots (10a interprète, 10b socle SurrealQL, 10c filtres à la réception, 10d
ManageSieve, 10e conformité, mesures et documents) ; supprimé au sous-lot 10e une fois exécuté
(régime pré-production, `.agents/AGENTS.md` §0.3, point 4 ; son texte reste dans l'historique
Git). Ce qui doit lui survivre est ici ; l'état de chaque partie est décrit par les sections
« État actuel : filtres Sieve », « État actuel : filtres Sieve à la réception », « État actuel :
`lyxal_mail::managesieve` » et, pour l'interprète, par le README de
[`lyxal_mail_proto`](../lyxal_mail_proto/README.md) ; les points ouverts par la
[`ROADMAP.md`](ROADMAP.md).

**Réponses aux questions Q1 à Q12 (toutes recommandations retenues le 2026-12-03)** :

| # | Question | Réponse |
| :-: | :--- | :--- |
| Q1 | Redirection vers l'extérieur | **Fermée par défaut**, ouverte organisation par organisation (`sieve_redirect_external`) ; redirections entre comptes de l'installation toujours permises |
| Q2 | Visibilité de l'administrateur | Liste des comptes dont le script actif redirige, avec la date d'activation, sans texte, nom ni adresse (`fn::mail_sieve_redirect_list`, `mail.domain.manage`) |
| Q3 | Refus (`reject`) | `550` quand tous les comptes de la transaction refusent ; sinon avis de refus **seulement à un expéditeur authentifié**, rien sinon (écart assumé à la RFC 5429) |
| Q4 | Expressions régulières | moteur `regex` (temps linéaire) ; référence arrière refusée à l'enregistrement |
| Q5 | Rangement du texte des scripts | **en base**, lisible du seul titulaire ; seul le corps des messages est chiffré |
| Q6 | Notifications (`enotify`) | non offertes (à revoir avec le webmail et `lyxal_notification`) |
| Q7 | Droit de gérer ses filtres | permission existante `mail.mailbox.access`, mot de passe d'application limité au protocole `managesieve` (lot séparé de `lyxal_auth`, fait : ci-dessous) |
| Q8 | Réponse d'absence « simple » | au lot 12 (JMAP `VacationResponse`), par une fiche à part (décision J11), jamais rangée parmi les scripts ; le nom `vacation` n'est pas réservé |
| Q9 | Limites par défaut | 32 scripts, 64 Kio par script, 1 Mio en tout, 3 redirections par message, une réponse d'absence par correspondant et par jour (une heure au plus court) ; scripts hors quota de courrier ; réglables par l'organisation sous le plafond de l'installation |
| Q10 | Scripts imposés par l'organisation | au lot 13 ; `include :global` refusé d'ici là |
| Q11 | Source Pigeonhole pour les essais | figée (`SOURCES.md` §1), jamais copiée |
| Q12 | Filtres sur les messages rangés par l'utilisateur et les avis | filtres seulement sur le courrier **reçu** : port 25, route locale entre organisations, adresses de retour |

**Décisions du plan (V1 à V13)** : V1 interprète porté de Stalwart dans
`lyxal_mail_proto::sieve`, sans `unsafe`, sans les extensions propres à Stalwart ; V2 profil
d'extensions (`Profile::lyxal`) ; V3 bornes (instructions, mémoire, échéance de 200 ms, texte lu)
et garde implicite au-delà ; V4 étape « filtres » par compte, messages produits mis en file avant
l'inscription sous clé d'idempotence ; V5 inscription vers plusieurs dossiers et sans cible par
`fn::mail_delivery_commit` réécrite ; V6 origines d'envoi `redirect` et `vacation` ; V7
redirection extérieure fermée par défaut (Q1) ; V8 `reject` selon Q3 ; V9 moteur `regex` (Q4) ;
V10 texte des scripts en base (Q5) ; V11 ManageSieve sur le port 4190 en `STARTTLS`, droit de
Q7 ; V12 événements `mail.sieve.activated` et `.deactivated` sans donnée personnelle ; V13 source
Pigeonhole pour les essais (Q11).

**Décisions prises en cours d'exécution (validées par le CTO les 2026-12-03 et 2026-12-04)** :

* **10b — liste de l'administrateur (Q2)** : une adresse de redirection peut être calculée à la
  réception ; la liste montre tous les comptes dont le script actif redirige (indication
  `redirect_dynamic`), compte et date seulement.
* **10b — script cassé** : non rendu par la résolution, le message est remis sans filtre.
* **10b — `sieve_redirect_external`** : réglé par l'organisation, sans plafond de l'installation.
* **10c — `reject`** : avis de non-remise (DSN) au lieu d'un MDN (RFC 5429), écart assumé.
* **10c — avis de refus après un refus temporaire** : la raison du refus est gardée avec la
  fiche d'idempotence de la remise (`mail_delivery.rejected`) ; un nouvel essai reçoit le même
  refus et l'avis est repris sous sa clé d'idempotence, jamais deux fois.
* **10c — décision « déjà vu » de `vacation` et `duplicate` coordonnée entre remises et nœuds** :
  identifiant réservé en base pour la remise (`fn::mail_sieve_seen_claim`) avant les envois,
  **réservation de 15 minutes au plus**, échéance de la période posée par l'inscription —
  **validée par le CTO le 2026-12-04**.
* **10c — garde implicite à côté d'une copie `:fcc`** : une copie `:fcc` de réponse d'absence ne
  compte pas comme un rangement du message reçu ; une redirection refusée rétablit la garde à
  côté d'elle — **validée par le CTO le 2026-12-04**.
* **10c — débit des réponses d'absence en rafale sur un même compte** (6 remises/s) : accepté,
  repris avec les travaux de performance.
* **10c — avis reçus sur une adresse de retour (`rp=`)** : passés aux filtres au 10e (fait,
  ci-dessous).
* **10d — mot de passe limité au protocole ManageSieve (Q7)** : fait par un lot séparé de
  `lyxal_auth` (validé par le CTO le 2026-12-04) : chaque mot de passe d'application porte les
  protocoles choisis à sa création (`smtp`, `imap`, `pop3`, `managesieve`, `dav`, `jmap`), et
  `lyxal_auth` refuse tout autre protocole avant d'ouvrir une session
  (`AUTH_APP_PASSWORD_PROTOCOL_NOT_ALLOWED`, traduit en `forbidden` par l'hôte).
* **10d — `SETACTIVE`** (39 ms au 95e centile, cible 30 ms) : activation par nom sans lecture du
  texte, faite au 10e (ci-dessous).
* **10d — écoute sans service** : arrête le démarrage de l'hôte (erreur de configuration
  visible).
* **10e — extensions DSN et `deliverby`** : leur lecture est retirée du compilateur (aucune
  n'entre au profil).
* **10e — suite Pigeonhole** : tous les échecs triés, ceux des extensions retenues corrigés,
  les autres classés (README de `lyxal_mail_proto`, « Suite Pigeonhole ») ; plancher relevé à
  404.
* **10e — `test_error :count`** : le compilateur s'arrête à la **première** erreur et n'en rend
  qu'une, là où Pigeonhole les compte toutes (63 tests de la suite) ; **écart accepté**. Un
  script fautif est toujours refusé, avec la ligne et la colonne de sa première erreur.

**Sous-lot 10e (conformité, mesures, documents définitifs)** :

* `fn::mail_sieve_script_activate` réécrite en place (régime pré-production) : script désigné
  par son identifiant (`script`) ou par son **nom** sans la casse (`name`), lu par l'index
  `(account, name_key)` **sans son texte** ; les deux ensemble refusés
  (`MAIL_INVALID_PARAMETERS`), nom absent `MAIL_SIEVE_SCRIPT_NOT_FOUND`. `SETACTIVE` de
  ManageSieve fait un seul appel (`SieveActivateParams::name`) ; banc SurrealQL
  (`tests/filtres.test.surql` : activation par nom, casse, nom absent, paramètres en conflit) ;
* avis et réponses automatiques reçus sur l'adresse de retour `rp=` d'un dépôt authentifié
  filtrés par le script actif du compte expéditeur (`fn::mail_recipient_resolve` rend `sieve`
  pour `kind: return` ; `ReturnTarget::sieve` ; bancs `tests/retours.test.surql` et essai
  `a_report_on_a_return_address_passes_the_sender_filters` de `tests/it/returns.rs`) ;
* interprète : extensions DSN et `deliverby` retirées, corrections de conformité, `extracttext`
  dans `foreverypart` seulement ; Pigeonhole de 349 à **404** tests réussis (README de
  `lyxal_mail_proto`) ;
* conformité ManageSieve avec deux clients indépendants (ci-dessous) ; mesures de bout en bout ;
* README, ROADMAP et SOURCES de `lyxal_mail`, `lyxal_mail_proto` et `apps/lyxal-groupware` mis à
  l'état définitif du lot ; `.agents/AGENTS.md` §6 mis à jour ; plan supprimé.

**Oracle différentiel `sieve-test`** (prévu par le plan) : **non fait** — `sieve-test` (paquet
`dovecot-sieve`) n'est pas installé sur la machine des essais ; ouvert dans la feuille de route
de `lyxal_mail_proto`.

### Conformité : clients ManageSieve (sous-lot 10e)

`scripts/conformance/managesieve.sh` (hors CI : téléchargement de `sievelib` par pip) lance
l'essai ignoré `managesievetest_server` de `lyxal-groupware` (hôte complet, base embarquée
neuve, écoute `managesieve` en `STARTTLS`, certificat d'essai vérifié par les clients), puis :

* **`sievelib` 1.6.0** (Python, MIT ; `scripts/conformance/managesieve_sievelib.py`) : 34
  étapes vérifiées — `STARTTLS` et `AUTHENTICATE PLAIN`, `IMPLEMENTATION`, extensions annoncées
  et non annoncées (`enotify`, `envelope-dsn`, `redirect-deliverby`), `LISTSCRIPTS`,
  `HAVESPACE`, `CHECKSCRIPT` valide et invalide (erreur rendue par sa ligne), `PUTSCRIPT` par
  littéral `{n+}`, `SETACTIVE`, `GETSCRIPT` (texte identique ;
  `NONEXISTENT`), `RENAMESCRIPT` (actif gardé ; `ALREADYEXISTS`), `DELETESCRIPT` de l'actif
  refusé (`ACTIVE`), `SETACTIVE ""`, suppressions, mot de passe faux refusé ;
* **`sieve-connect` 0.90** (Perl, BSD-3-Clause, paquet du système ; une session par commande,
  certificat vérifié par `--tlscafile`) : 11 étapes — `CHECKSCRIPT` valide et invalide,
  `PUTSCRIPT`, `SETACTIVE`, `LISTSCRIPTS`, `GETSCRIPT` (texte identique), `DELETESCRIPT` de
  l'actif refusé, désactivation, suppression, liste vide.

**Passage du 4 décembre 2026 : aucun écart** pour les deux clients. `imtest` / `sivtest` de
Cyrus ne sont pas disponibles sur la machine des essais.

### Mesures de bout en bout du lot 10

Objectifs du plan (machine de mesure : machine virtuelle de 4 cœurs partagée, base embarquée
`mem://` dans le processus ; remesure sur la machine de référence du CTO à faire avec les autres
objectifs, `ROADMAP.md`) :

Passage du 4 décembre 2026, profil optimisé, essais `#[ignore]` lancés un à un (`cargo test -p
lyxal_mail_proto --release --test sieve_measures -- --ignored --nocapture --test-threads 1` ;
`cargo test -p lyxal_mail --release --test it -- --ignored --nocapture
measures_delivery_with_and_without_a_script` puis `measures_managesieve`). La machine était plus
chargée qu'aux passages des 10a, 10c et 10d (mêmes essais 20 à 50 % plus lents) : les écarts
comptent plus que les valeurs absolues.

| Mesure | Objectif du plan | Résultat | Tenu ? |
| :--- | :--- | :--- | :-: |
| Compilation d'un script de 5 Kio (100 règles) ; de 64 Kio | p95 ≤ 2 ms ; ≤ 50 ms | p95 174 µs ; p95 2,1 ms | oui |
| Exécution de 100 règles `header` / `address` / `fileinto`, message de 10 Kio | p99 ≤ 1 ms | p99 71 µs | oui |
| Pire cas : 10 000 instructions ; `body` sur 1 Mio ; `regex` | ≤ 200 ms | 30 µs ; arrêt à l'échéance, 201 ms au plus ; 6,5 ms au plus | oui (échéance dépassée d'une lecture du message au plus) |
| Portage comparé au code d'origine | écart ≤ 20 % | + 17 % (compilation), + 7 % (exécution) en médiane (10a, même machine) | oui |
| Remise à un compte avec script (cache chaud), 200 remises | écart p95 ≤ 5 ms | sans script p50 95,0 / p95 121,9 ms ; script de 20 règles p50 100,8 / p95 122,7 ms | oui (écart p95 0,8 ms) |
| Débit de remise, 100 % des comptes à script (8 à la fois) | ≥ 90 % du débit sans script | 13 remises/s contre 12 | oui |
| Résolution de `RCPT TO` avec lecture du script actif | écart p95 ≤ 1 ms | écart dans le bruit (banc SurrealQL du 10b : 7 à 12 ms sans, 8 à 10 ms avec) | oui |
| Réponse d'absence : identifiant vu et mise en file | p95 ≤ 30 ms, hors transaction d'inscription | remise avec réponse p50 185 / p95 233 ms contre 95 / 122 ms sans (mise en file d'un envoi : trois allers-retours et un fichier chiffré) ; 4 remises/s, 8 à la fois sur le même compte | **non** (débit en rafale accepté par le CTO au 10c ; à remesurer sur la machine de référence) |
| ManageSieve : `PUTSCRIPT` de 64 Kio | p95 ≤ 150 ms | p50 30 / p95 37 à 46 ms (compilation comprise) | oui |
| ManageSieve : `LISTSCRIPTS` de 32 scripts | p95 ≤ 20 ms | p50 11 à 14 / p95 11 à 17 ms | oui |
| ManageSieve : `SETACTIVE` | p95 ≤ 30 ms | activation par nom : p50 41 à 50 / p95 52 à 66 ms (trois passages) ; ancienne forme (`fn::mail_sieve_script_get` puis activation) dans les mêmes conditions : p50 49 à 55 / p95 71 à 73 ms | **non** (gain d'environ 20 % ; reste : deux écritures, chacune avec sa garde et la publication de son événement, `mail.sieve.deactivated` puis `mail.sieve.activated`) |
| Mémoire : script compilé de 5 Kio ; 10 000 scripts | ≤ 200 Mio par nœud | code compilé de 8 048 octets pour 5 Kio (≈ 80 Mio pour 10 000 scripts de cette taille dans le cache, borné à 10 000) | oui (estimé sur la taille du code compilé, non mesuré dans le processus) |

Exécution d'un script dans la remise : 8,1 ms en moyenne, demandes à la base comprises (800
exécutions, dont 400 réponses d'absence), 143 ms au plus (premier passage, cache vide).

**Possibilités SurrealDB évaluées** (checklist §13 des standards ; vérifiées sur le binaire
`surreal` 3.3.4, base en mémoire, sous-lots 10b et 10e) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Champ calculé (`VALUE`) et **index unique** pour « un script actif par compte » (`active_account`) | **utilisé** (`NONE` multiples admis, second actif refusé par l'index, bascule de l'actif dans une transaction) |
| Index unique composé `(account, name_key)`, `name_key` calculé en minuscules | **utilisé** : noms sans la casse ; lecture de l'activation par nom (10e) |
| Taille en octets d'une chaîne (`array::len(<array><bytes>$s)`) | **utilisé** pour `size` et les limites (`string::len` compte les caractères) |
| Projection sans `content` et `UPDATE ONLY … RETURN id` pour l'activation | **utilisés** (10e) : le texte (64 Kio au plus) n'est plus lu ni rendu par `SETACTIVE` |
| Table de relation compte → script | **non retenue** : un lien `record<mail_account>` suffit, aucun parcours de graphe |
| Script actif rangé dans `mail_account` | **non retenu** : `mail_account` est écrit à chaque message ; l'index unique se lit sans toucher cette fiche (lecture du script actif à la résolution : écart dans le bruit, 10b) |
| `LIVE SELECT` pour invalider les scripts compilés des nœuds | **non retenu** : la version rendue par la résolution sert de clé du cache |
| `CHANGEFEED` / `SHOW CHANGES` | **non retenu** : seule la version courante sert ; changements de l'actif publiés par événements |
| Événements (`DEFINE EVENT`) | **utilisés** : garde de `mail_sieve_script`, publication `mail.sieve.*` par `fn::event_publish` |
| Permissions par table et par champ | **utilisées** : règle de lecture par fiche de `mail_message` pour `mail_sieve_script`, nom et texte cachés à l'administrateur ; `mail_sieve_seen` fermée hors session système et compte de service |
| Transactions | **utilisées** : activation (deux fiches), inscription multi-dossiers et identifiants vus dans la transaction de remise, réservation `fn::mail_sieve_seen_claim` |
| Identifiant composé (`⟨<compte>_<empreinte>⟩`) pour `mail_sieve_seen` | **utilisé** : lecture directe sans index ; index `expires_at` pour la purge |
| Recherche plein texte, `HNSW` | **non retenus** : rien à chercher dans les scripts |
| Séquences pour `version` | **non retenues** : compteur propre à chaque script, avancé sous la garde |
| Vues (`DEFINE TABLE … AS SELECT`), index `COUNT` | **non retenus** : 32 scripts au plus par compte |
| `FLEXIBLE` | **non retenu** : `summary` a une forme fermée, typée |
| `DEFINE ACCESS` | **non retenu** : sessions existantes |

## Lot 12 : décisions du CTO et bilan

Plan du lot 12 (JMAP du courrier) validé par le CTO et exécuté en dix sous-lots, 12a à 12j. Ce qui
doit lui survivre est ici ; l'état de chaque partie est décrit par les sections « … JMAP » de ce
fichier, par les README de [`lyxal_mail_proto`](../lyxal_mail_proto/README.md), de
[`lyxal_jmap`](../lyxal_jmap/README.md) et de
[`lyxal-groupware`](../../apps/lyxal-groupware/README.md) ; les points ouverts par la
[`ROADMAP.md`](ROADMAP.md).

### Décisions encore valables

| # | Question | Réponse |
| :-: | :--- | :--- |
| J1 | Un message dans plusieurs dossiers | **non** : `maxMailboxesPerEmail` vaut 1, permis par la norme ; les étiquettes sont des mots-clés |
| J2 | Messages `\Deleted` d'IMAP | absents de JMAP (RFC 8621 §4.1.1) ; `$deleted` refusé en écriture |
| J3 | Connexion | mot de passe d'application en Basic ; `Bearer` et CORS avec le webmail |
| J7 | Aperçu | calculé à la demande, gardé en mémoire ; jamais en clair en base |
| J8 | Téléversements | gardés 24 h, 50 Mo par fichier, 1 Gio et 1 000 fichiers par compte, hors quota |
| J9 | Services push | liste d'hôtes connus, élargie par l'exploitant ; `keys` obligatoire, plus strict que la norme |
| J11, G-1 | Absence et filtres | à part l'une des autres ; une seule réponse, celle du script s'il en fait une |
| J12, F-8 | Envoi différé, annulation | 30 jours au plus ; délai d'annulation réglable, 0 par défaut |
| A-1 | `Email.id` | un par inscription : deux copies d'une même remise ont deux identifiants |
| D-1 | Requête trop coûteuse | `unsupportedFilter` ou `unsupportedSort`, jamais une liste tronquée ni un total faux |
| E-3 | Écriture d'issue inconnue | jamais rejouée par le serveur ; `ifInState` protège le client qui recommence |
| F-5 | Envois des ports 587 et 465 | absents d'`EmailSubmission` : ils n'ont ni `Email` ni identité |
| F-6 | Renvoyer tel quel un message reçu | refusé (`forbiddenFrom`) : son auteur est un tiers |
| H-1 | Droit retiré | connexion fermée en 30 s au plus |
| Z-1 | `Email/queryChanges` | listes filtrées sur ce que porte le message, triées par réception |
| Z-2 | `dsnBlobIds` | reste vide : aucun logiciel examiné ne le lit |
| Z-3 | Journal | bibliothèques HTTP muettes sous `info`, quel que soit `RUST_LOG` |
| Z-4 | Suites publiques | hors CI, comme `imaptest` |

### Écarts volontaires

À la valeur par défaut de la norme, chacun pour un logiciel nommé :

| Écart | Logiciel qui en a besoin |
| :--- | :--- |
| `subParts` rendu dans `bodyStructure` même sans `bodyProperties` | **Bulwark** : il demande `bodyStructure` seul et parcourt `subParts` pour trouver les pièces jointes |
| Tri : `keyword`, `collation` et `position` acceptés là où ils ne servent pas, s'ils ne demandent rien | **jmapc** : il les envoie toujours |
| `undoStatus` `pending` ou `final` accepté, sans effet, à la création d'un envoi, et `pending` toujours rendu : l'envoi reste annulable ; `canceled` refusé | **meli** : il envoie `final`, et annoncerait parti un message refusé |
| EventSource : `retry:` envoyé seulement quand le nœud s'arrête | **meli** : il se reconnecte sans fin s'il le reçoit à l'ouverture |

À ce que la norme permet sans l'exiger :

* `Mailbox/queryChanges`, `EmailSubmission/queryChanges`, `Quota/queryChanges` : toujours
  `cannotCalculateChanges`, annoncé par `canCalculateChanges: false` ;
* un fil ne change jamais après l'arrivée d'un message (décision M7) : une réponse arrivée avant le
  message d'origine reste dans un autre fil. L'algorithme est libre (RFC 8621 §3) ;
* deux dossiers de même nom sous un même parent : `invalidProperties` ;
* un compte d'origine sans la méthode demandée : `fromAccountNotFound` ;
* `Blob/get` et `/lookup` (RFC 9404), MDN (RFC 9007) et comptes partagés : absents.

### Conformité (sous-lot 12j)

`scripts/conformance/jmap.sh` joue deux suites publiques contre l'hôte complet ; versions et licences :
[`scripts/conformance/README.md`](../../scripts/conformance/README.md).

**`jmapio/jmap-test-suite`** : 279 essais obligatoires réussis, 14 échecs, 11 non joués ; les 5
recommandés réussis.

| Échecs | La suite attend | Nous |
| :--- | :--- | :--- |
| `mailbox/query-changes-*` (4) | des changements | `cannotCalculateChanges`, permis par RFC 8620 §5.6 |
| `mailbox/set-duplicate-name-same-parent` | `alreadyExists` | `invalidProperties` : RFC 8621 §2 interdit le doublon sans nommer d'erreur, et `alreadyExists` est défini pour `/copy` (RFC 8620 §5.4) |
| `thread/get-thread-by-id`, `email/get-thread-id-consistent`, `email/filter-some-in-thread-have-keyword`, `email/filter-none-in-thread-have-keyword`, `email/collapse-threads-sort-determines-representative` (5) | un fil qui réunit une réponse importée avant son origine | deux fils (M7) |
| `email/get-mailbox-ids`, `email/set-update-add-mailbox`, `email/set-update-remove-mailbox`, `email/set-destroy-removes-from-all-mailboxes` (4) | un message dans deux dossiers | un seul (J1) |
| Non joués : comptes partagés (5), service public `smee.io` (6) | | partage absent ; push couvert par notre faux service |

**`fastmail/JMAP-TestSuite`** : 173 fichiers.

| Échecs | La suite attend | Nous |
| :--- | :--- | :--- |
| `Mailbox/queryChanges/basic` | des changements | `cannotCalculateChanges`, annoncé par `canCalculateChanges: false` (RFC 8620 §5.6) |
| `Email/import/good-imports`, `Mailbox/set/destroy/…mail-in-other-boxes` | un message dans deux dossiers | un seul (J1) |
| `Email/query/filtering` | des réponses aux sujets différents dans un même fil | un autre fil : RFC 8621 §3 conseille de comparer le sujet |
| `Email/queryChanges/simple` | filtre `text` et tri par sujet | `cannotCalculateChanges`, à dessein (Z-1) |
| `Email/set/…content-transfer-encoding…`, `…headers-property-forbidden-in-body-structure`, `…no-size-with-partid`, `Mailbox/set/create/immutable-fields`, `Mailbox/set/update/basic` | le refus, avec les noms exacts choisis par la suite dans `properties` | le même refus, avec la propriété de premier niveau : RFC 8620 §5.3 demande la liste des propriétés fautives, sans définir de chemin dans une propriété (`bodyStructure/size`, `myRights/mayRename`) |
| `Email/set/…email-body-value-restrictions` | `isTruncated: null` accepté | refusé : « MUST be either false or omitted » (RFC 8621 §4.6) |
| `EmailSubmission/get/basic` | un `charset` dans `bodyValues` accepté | refusé : la propriété n'existe pas |
| `Mailbox/get/limiting-properties`, `some-entities` | `isSubscribed` faux à la création | vrai : « SHOULD default to […] true for any new Mailboxes created by the user themself » (RFC 8621 §2) |
| `Mailbox/query/filtering-with-filter-operators` | tri des noms selon la casse | sans la casse : le choix est laissé au serveur (RFC 8620 §5.5) |
| `Mailbox/query/sorting-and-limiting` | `position` 0 au-delà du total | le total, et la liste vide exigée : « If "position" is >= "total", this MUST be the empty list » (RFC 8620 §5.5), ce qu'une réponse à 0 contredirait |

**Logiciels.** Lancés contre l'hôte, ou rejoués d'après leur code ; leurs suites de requêtes sont en CI
(`apps/lyxal-groupware/tests/it/jmap_software.rs`).

| Logiciel | Résultat |
| :--- | :--- |
| `aerc` | tout réussi, dont les messages arrivés en direct ; copier un message dans un second dossier est refusé (J1) |
| `meli` | tout réussi, envoi compris, sauf copier un message dans un second dossier (J1). Après un envoi, il range lui-même une copie dans « Envoyés » : le message y est deux fois. Au commit examiné, il oublie parfois de démarrer son suivi en direct ; essayé avec ce défaut corrigé dans notre copie |
| `jmapc` | tout réussi |
| `jmap-client` | **inutilisable tel quel** : il annonce trois capacités de brouillon, et RFC 8620 §3.6.1 impose `unknownCapability`. Sans elles, tout réussi sauf `"keywords/x": false` et `maxChanges: 0`, contraires à la norme |
| Bulwark, Twake Mail | suites rejouées, toutes réussies ; depuis un navigateur, ils ont besoin de CORS (J3) |
| Group-Office | écarté : il ne parle qu'à son propre serveur |
| Mailtemps | application fermée, sur téléphone : essais réels du lot 22 |

### Possibilités SurrealDB évaluées

Vérifiées sur le binaire `surreal` 3.3.4, sous-lots 12a à 12i.

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Champ `VALUE` et index d'un seul champ, pour les pages par date | **utilisés** : les deux bornes sont suivies, dans l'ordre de lecture. Un index composé (dossier, date) n'en suit qu'une : une page ancienne relit tout ce qui est plus récent |
| Index unique `(account, email_id)` | **utilisé**, un identifiant à la fois : 50 µs, contre 250 à 300 ms pour `email_id IN $liste` |
| `account = $a AND modseq > $s ORDER BY modseq LIMIT n` | **utilisé** : 0,8 ms ; 250 ms si une borne haute est ajoutée |
| `ORDER BY id DESC LIMIT` sur une plage d'identifiants | **évité** : rend des fiches fausses (défaut de 3.3.4) |
| `due_at <= time::now()` sur un champ facultatif | **piège** : `NONE` est plus petit que toute date ; une borne basse est écrite |
| `LIVE SELECT` | **utilisée**, une par table et par nœud. 1 000 requêtes sur une table ajoutent 10 à 15 ms à chaque écriture de tous les comptes |
| `CHANGEFEED`, `SHOW CHANGES` | **non retenu** : refusé dans une fonction, sans filtre par compte ni par droit |
| Séquences | **non retenues** : une transaction annulée laisse un trou ; le numéro avance dans la transaction du compte |
| Champs `COMPUTED` | **non retenus** : ils ne s'indexent pas |
| Vues (`AS SELECT`), index `COUNT` | **non retenus** : une fiche de plus à retirer par message ; les compteurs sont tenus avec les fiches |
| Recherche plein texte | **utilisée** : l'index à jetons opaques du lot 9. `search::score` et `search::highlight` sans objet, aucun mot n'y est lisible |
| Tables de relation | **non retenues** : un message a un dossier et un fil, tous deux indexés ; une arête retirée coûte un `DELETE` de plus |
| `DEFINE EVENT`, transactions, `REFERENCE ON DELETE CASCADE`, permissions par table, objets imbriqués | **utilisés** |
| Similarité (`HNSW`), nouvel accès (`DEFINE ACCESS`) | sans objet |

## Lot 9 : décisions du CTO et bilan

Plan du lot 9 (recherche plein texte, `SORT`, `THREAD`, POP3) validé par le CTO le 1er décembre
2026, exécuté en six sous-lots (9a à 9f) ; supprimé au sous-lot 9f une fois exécuté (régime
pré-production, `.agents/AGENTS.md` §0.3, point 4 ; son texte reste dans l'historique Git). Ce
qui doit lui survivre est ici ; l'état de chaque partie est décrit par les sections « État
actuel : index plein texte », « Tri et fils », « État actuel : `lyxal_mail::pop3` », les mesures
par « Mesures » et « Mesures de bout en bout », les points ouverts par la [`ROADMAP.md`](ROADMAP.md).

**Décisions du plan (R1 à R9, réponses aux questions Q1 à Q10, toutes recommandations retenues)** :

| # | Décision |
| :-: | :--- |
| R1, R2 (Q1) | Index plein texte de SurrealDB sur des **jetons opaques par compte** (HMAC-SHA256 tronqué à 80 bits) ; clé de recherche par compte scellée par la clé « fichiers » de l'organisation (extension `HmacKey::seal` / `open` de `lyxal_crypto`, `FileKeys::seal_hmac_key` / `open_hmac_key` de `lyxal_secrets`) |
| R3 (Q2, Q3) | `BODY`, `TEXT`, `HEADER` cherchent des **mots** (et racines) ; `SUBJECT`, `FROM`, `TO`, `CC`, `BCC` des **débuts de mots** ; préfixes sur le sujet et les adresses seulement |
| R4 (Q7) | Indexation hors de la transaction de remise, worker de rattrapage, repli borné du lot 8 pour les contenus pas encore indexés |
| R5 (Q4, Q5) | Extraction des pièces jointes portée de Stalwart `text-extract` dans `lyxal_mail_proto::extract`, **sans `pdf/crypt`** : PDF chiffrés non lus, comptés, décision après les essais réels |
| R6 (Q6) | Clés de tri et décalage horaire de `Date` (`sent_offset`) rangés : `SORT DATE`, `SENT*` et `ENVELOPE` dans le fuseau de l'en-tête |
| R7 (Q10) | Contrôle allégé (`fn::validation_checks_report`) des écritures du worker par lots (`fn::mail_search_index_write`) |
| R8 (Q8) | POP3 sans `APOP`, `INBOX` seule, `\Seen` posé par `RETR` (`pop3.mark_seen`) |
| R9 | ManageSieve au lot 10, avec Sieve |
| Q9 | `CONTEXT=SEARCH`, `CONTEXT=SORT` et `PARTIAL` hors du lot 9 (`PARTIAL` à revoir avec le webmail) |

**Décisions du CTO prises en cours de lot** :

* **Après 9a** : documents de l'index lus sous la session système de l'hôte après un **seul**
  contrôle `fn::mail_can` du titulaire (`fn::mail_mailbox_scope` puis
  `fn::mail_search_text_resolve`), ensembles trouvés gardés d'une fenêtre à l'autre ; état de
  l'index compté à la demande, sans compteur sur `mail_account` ; `fn::mail_search_reindex`
  réservée au compte de service et à la session système ; objectif de place sur disque fixé
  après une mesure sur de vrais messages (toujours ouvert : `ROADMAP.md`).
* **Après 9c** : PDF chiffrés non lus jusqu'aux essais réels (mesure `search_pdf_encrypted`) ;
  pendant une réindexation vers une version plus haute du découpage, `NO [LIMIT]` « Index under
  construction » accepté pour un compte de plus de 50 000 contenus.
* **Après 9d** : décisions hors plan 1 à 9 du sous-lot validées (analyseurs écrits sur le modèle
  de Stalwart, champ `subject_reply`, pas de `fn::mail_sort_keys_check`, `sent_offset` gardé avec
  la date, lectures par plage quand les trouvés sont denses, `ALL` seul sans parcours, sujet coupé
  à 256 caractères, dates à la nanoseconde, bornes des réglages) ; lecture des clés de tri et des
  fils par une **requête propre plus légère** que `fn::mail_message_list`, faite au 9f
  (`fn::mail_message_keys`) ; `DISPLAYFROM` et `DISPLAYTO` comparés en minuscules Unicode simples
  (et non `i;unicode-casemap` de la RFC 5051) jusqu'aux essais réels.
* **Après 9e** : décisions hors plan 1 à 9 du sous-lot validées (projection des tailles distincte,
  effacement de `QUIT` en deux écritures par lot, ordre de `RETR`, message marqué refusé, lignes,
  codes de réponse, `CAPA`, délai, réglages) ; objectif `STAT` traité au 9f par la même lecture
  légère que le tri ; effacement de `QUIT` en deux écritures gardé (contrat de
  `fn::mail_message_expunge` inchangé) ; `CRLF` strict gardé, confirmé au 9f par `poplib` et
  `fetchmail`.

**Sous-lot 9f (conformité, mesures, documents définitifs)** :

* `fn::mail_message_keys` (ci-dessous) remplace les projections `sort`, `thread` et `uid_size`
  de `fn::mail_message_list` (rupture coordonnée : `MailStore::message_keys_sort`,
  `_thread`, `_sizes`, `MessageKeysParams` ; essais SurrealQL et Rust réécrits) ;
* `imaptest` relancé avec `SORT`, `THREAD`, `ESORT` annoncés ; écarts corrigés dans
  `lyxal_mail_proto` et la session ; dialogues POP3 avec `poplib` et `fetchmail` ; mesures de
  bout en bout de `SORT`, `THREAD`, `STAT` et `RETR` (essai `keys_load`) et côté base ;
* README, ROADMAP et SOURCES mis à l'état définitif du lot ; plan supprimé.

**Après 9f : décisions hors plan 1 à 13 du sous-lot validées par le CTO le 2026-12-03** :
`fn::mail_message_keys` fonction publique nouvelle qui remplace trois projections de
`fn::mail_message_list` (1) ; 5 000 clés par appel, plage dès qu'un quart des messages sont
trouvés, suite d'une plage par `next` (2) ; clés de tri tirées de la première entrée de
l'enveloppe (3) ; `i;ascii-casemap` en majuscules, étendu à `FROM`, `TO` et `CC` (4) ;
enveloppes `[fwd: …]` imbriquées ouvertes (5) ; membre de groupe réduit à un commentaire écarté
(6) ; route source obsolète rendue dans `adl` d'`ENVELOPE` et ignorée par les clés (7) ; lecture
des clés au nom de l'utilisateur (8, remplacée par la réponse à Q3 ci-dessous) ; mode
`stress-sort` d'`imaptest.sh` (9) ; serveur d'essai `pop3test_server`, `sslcommonname` imposé à
`fetchmail` (10) ; essai `index_load` sur un corpus téléchargé non versé (11) ; mentions « plan
du lot 9, §… » gardées dans les commentaires du code (12) ; `.agents/AGENTS.md` §6 non mis à jour
au 9f (13, remplacée par la réponse à Q8). **Réponses aux questions du 9f** :

| Question | Réponse du CTO (2026-12-03) |
| :-: | :--- |
| Q1 | Un message sans aucun champ d'en-tête est **accepté au dépôt `APPEND` du titulaire** (`lyxal_mail_proto::mime::parse_deposit` : enveloppe vide, une partie `text/plain` dont le corps suit la ligne vide de tête ; un texte sans ligne vide de tête, que `mail-parser` ne sait pas séparer, reste refusé `NO [PARSE]`) ; refus gardé à la réception SMTP et au dépôt des ports 587 et 465 (`parse`, `MimeError::NoHeader`) |
| Q2 | Sujet de base selon la **seule règle de la RFC 5256 §2.1**, écrite dans `lyxal_mail_proto` (`mime::subject`) au lieu de `thread_name` de `mail-parser` (non modifié) ; `Ad: x` reste `Ad: x` (essai de régression) |
| Q3 | Décision du 9a **étendue à `fn::mail_message_keys`** : un seul `fn::mail_can` du titulaire (`fn::mail_mailbox_scope`, ex-`fn::mail_search_scope`, commune à l'index et aux clés), puis lecture sous la session système de l'hôte avec le compte rendu par le contrôle ; toute autre identité refusée (`MAIL_PERMISSION_DENIED`), dossier d'un autre compte invisible (`MAIL_MAILBOX_NOT_FOUND`) |
| Q4 | Objectifs non tenus : **remesurer d'abord** avec un serveur SurrealDB séparé sur une machine proche de la production, puis choisir une piste (`ROADMAP.md`) ; rien d'autre à coder |
| Q5 à Q7 | Ouvertes (rotation de la clé « fichiers » et clés de recherche, objectif de place sur disque de l'index, PDF chiffrés) : `ROADMAP.md` |
| Q8 | `.agents/AGENTS.md` §6 mis à jour pour le 9f (lignes `lyxal_mail_proto`, `lyxal_mail`, `lyxal-groupware`) |

**`fn::mail_message_keys`** (sous-lot 9f, décision du CTO après le 9d : requête propre plus
légère que `fn::mail_message_list`) : `{ mailbox ; account (compte du dossier, rendu par
fn::mail_mailbox_scope) ; uid_min / uid_max avec limit, ou uids (1 à 5 000) ; fields : size |
sort | thread }` → `{ items (par UID croissant), next ({ uid_min } d'une plage qui n'a pas tout
rendu) }`. Entrées par `fn::validation_fields_execute` (`lyxal_core`) ; **session système de
l'hôte seulement** (décision du CTO du 2026-12-03, Q3), après un seul contrôle `fn::mail_can` du
titulaire par commande ou par photographie (`fn::mail_mailbox_scope`, au nom de l'utilisateur ;
côté Rust, paramètres construits par `MailboxGrant::keys`) ; toute autre identité :
`MAIL_PERMISSION_DENIED` ; dossier absent ou d'un autre compte : `MAIL_MAILBOX_NOT_FOUND` ; une
seule lecture bornée par appel, sans fenêtres : plage
d'identifiants écrite dans `FROM` (son `LIMIT` arrête le parcours) ou liste d'identifiants ; ni
`ORDER BY` ni filtre de dossier (ordre et dossier tenus par la clé d'identifiant, posée à
l'inscription et vérifiée par la garde). Projections : `size` (`uid`, `size` ; 50 000 par
appel), `sort` (`uid`, dates, taille, sujet de base coupé à 256 caractères, clés de tri ; 5 000),
`thread` (`uid`, dates, `Message-ID`, premier `In-Reply-To`, 50 dernières `References`, sujet de
base, marque de réponse ; 5 000). Elle remplace les projections `uid_size`, `sort` et `thread`
de `fn::mail_message_list` (rupture coordonnée du régime pré-production : wrappers
`MailStore::message_keys_sizes`, `_sort`, `_thread`, paramètres `MessageKeysParams`). Aucun code
d'erreur ni événement nouveau.

**Possibilités SurrealDB évaluées pour le sous-lot 9f** (checklist §13 des standards ; vérifiées
sur le binaire `surreal` 3.3.4 par `tests/tri.test.surql`, `tests/pop3.test.surql`, le banc
`bench_mail_module.py` et des essais à la main sur 20 000 messages, au nom du membre ; médianes
de 5 répétitions, machine de 4 cœurs) :

| Fonction de SurrealDB 3.3.4 | Décision |
| :--- | :--- |
| Lecture par plage d'identifiants **écrite dans `FROM`**, avec `LIMIT` | **utilisée** (`fn::mail_message_key_rows`) : `LIMIT` arrête le parcours (1 000 fiches d'une plage de 20 000 : 22 ms) ; la même plage passée dans une variable ou en paramètre de fonction est lue en entier malgré `LIMIT` (415 à 421 ms) : d'où une lecture par plage écrite dans chaque projection |
| `ORDER BY uid`, `WHERE mailbox = …` sur la plage | **non retenus** : l'ordre des clés d'identifiant est celui des UID et une clé de dossier n'a pas de `_` (la plage ne sort pas du dossier) ; 5 000 clés de tri : 157 ms sans, 208 ms avec |
| Lecture par liste d'identifiants (`SELECT … FROM $ids`) | **utilisée** pour les trouvés épars : 60 à 160 µs par fiche, contre 20 à 45 µs par fiche lue par plage ; d'où le seuil d'un quart de trouvés pour lire une plage |
| Forme `SELECT VALUE [uid, size]` (tableaux) pour la photographie | **non retenue** : 678 ms contre 574 ms pour des objets `{ uid, size }` (20 000 messages) |
| Lecture sous la session système après le contrôle unique du titulaire | **utilisée** (décision du CTO du 2026-12-03, Q3) : deux fois moins chère (tailles de 20 000 messages : 238 ms contre 494 ms au nom du membre), règle de lecture de chaque fiche évitée ; `fn::auth_session_valid({}).system` exigé, compte du dossier comparé à celui du contrôle |
| Table étroite ou vue (`DEFINE TABLE … AS SELECT`) des clés | **non retenue** (9d) : une écriture de plus par remise, copie, déplacement, effacement, pour un gain mesuré faible |
| Index composés, `ORDER BY` par SurrealDB | **non retenus** (9d) : tri en Rust sur les clés lues |
| Permissions par table, `fn::mail_can` | **utilisées** sans changement pour le contrôle (`fn::mail_mailbox_scope`) ; refus d'un autre membre, de l'administrateur, d'une autre organisation, et lecture des clés refusée au titulaire et au compte de service eux-mêmes (`tri.test.surql`, `pop3.test.surql`) |
| Champs calculés, séquences, `LIVE SELECT`, `CHANGEFEED`, `HNSW`, plein texte, tables de relation, événements, transactions nouvelles | **non retenus** : une lecture seule, rien à calculer, suivre, chercher, relier ni publier de plus |

## État actuel : retours, rétrodiffusion et transfert (sous-lot 6f du lot 6)

Décisions E20, E21, E23, E25. Rust : `src/delivery/reception.rs` (`Reception` : chemin de
réception commun au port 25 et à la route locale), `src/dsn/bounce.rs` (`BounceProcessor`),
`src/smtp/session/returns.rs` (session SMTP du port 25).

Chemin commun (`Reception::receive`), pour toute la transaction et dans cet ordre : **une seule
analyse antivirus** (`DeliveryPipeline::screen`), puis la remise aux comptes
(`DeliveryPipeline::deposit`, sans seconde analyse), les avis reçus sur les adresses de retour,
puis les transferts des alias. Message infecté : `554 5.7.1` (route locale : échec définitif
`5.7.1`) ; antivirus configuré mais injoignable : `451 4.3.0`, comme la réception du lot 5 ;
dans les deux cas rien n'est inscrit ni remis, ni aux comptes, ni sur une adresse de retour
(module, transfert ou avis compris), ni vers l'extérieur.

| Cas, à la réception du port 25 | Règle | Réponse |
| :--- | :--- | :--- |
| `RCPT TO:<rp=<jeton>@<domaine>>` | jeton connu, sur le domaine de l'adresse d'enveloppe de son envoi, valable jusqu'à 14 jours après la fin de l'envoi (`fn::mail_recipient_resolve`, `kind: return`) ; jamais réexpédiée vers l'extérieur (aucun relais) | `250 2.1.5` ; jeton inconnu, échu ou sur un autre domaine : `550 5.1.1`, comme une adresse absente |
| Rapport `delivery-status` sur une adresse de retour | lu par `lyxal_mail_proto::dsn::parse_dsn` après l'antivirus et la remise aux boîtes ordinaires de la transaction ; destinataires inscrits par `fn::mail_return_record` (échec d'un destinataire remis ou relayé → `bounced`, événement `mail.submission.bounced` ; retards, remises et adresses inconnues de l'envoi seulement comptés) ; rejouable : un nouvel essai de l'expéditeur ne change rien | `250` après l'inscription ; panne : `451 4.3.0` |
| Message sur l'adresse de retour d'un dépôt authentifié | avis, ou réponse automatique qui vise le `Return-Path` (RFC 3834) : remis dans la boîte de réception du compte expéditeur par la chaîne de remise (analyse déjà faite, idempotence) ; compte désactivé ou supprimé : écarté | infecté : `554 5.7.1` |
| Message sur l'adresse de retour d'un module, d'un transfert ou d'un avis | inscrit s'il est un rapport, puis écarté (aucune boîte où aller), compté | `250` |
| Rétrodiffusion | rapport `delivery-status` (lisible ou non) à expéditeur vide adressé à une adresse ordinaire d'un domaine dont `backscatter_protection` est vrai (défaut) : forgé, nos envois n'ayant jamais une adresse ordinaire en enveloppe ; les autres messages à expéditeur vide (accusés de lecture RFC 8098, réponses d'agenda) restent acceptés | `550 5.7.1 Delivery status notification refused`, motif `backscatter` compté |
| Alias à cibles extérieures (`forward_to`) | remis aux comptes de l'alias, **puis** un envoi d'origine `forward` mis en file (1 à 10 cibles) : contenu tel que rangé (nos `Received` et `Authentication-Results`, sans `Return-Path`), adresse de retour `rp=<jeton>@<domaine de l'alias>` tirée par `OsRng` (aucune réécriture SRS : l'adresse d'origine reste en base), ni signature DKIM ni ARC (lot 7), réception d'origine gardée (`envelope_from`, SPF de `MAIL FROM`, `envelope_dkim`) ; clé d'idempotence `delivery_key(alias, expéditeur, octets reçus)` : un nouvel essai de l'expéditeur retrouve le transfert déjà en file (aucun second envoi, limite prise une fois) | `250` seulement après la remise **et** la mise en file ; limite `forward_messages_per_day` de l'organisation atteinte : remise locale seule, transfert compté (`forwards_limited`) et sonde « dégradé » une heure ; transfert refusé par la file (alias désactivé entre-temps) : compté |
| Avis d'un transfert | échec, retard ou succès demandé d'un destinataire extérieur : avis mis en file vers l'adresse d'enveloppe d'origine **seulement si** elle était authentifiée (SPF `pass` sur `MAIL FROM`, ou signature DKIM valide hors mode d'essai dont `d=` est le domaine de cette adresse ou son domaine d'organisation ; un DMARC `pass` obtenu par le seul `From` ne suffit pas) ; sinon aucun avis n'est dû ; clé d'idempotence (empreinte du destinataire et des octets de l'avis, déterministe) : jamais mis en file deux fois | avis d'origine `dsn`, `MAIL FROM:<>`, envoyé par le worker |

Route locale (envoi d'un compte ou d'un module de l'installation vers un alias à cibles
extérieures) : même chemin commun, donc même transfert (limite, adresse de retour à jeton, clé
d'idempotence : une remise reprise par le worker ne transfère pas deux fois). Réception d'origine
gardée : `envelope_from` = adresse de retour `rp=` de l'envoi, `spf` = `none` (aucun contrôle SPF
sur la route locale, comme dans son `Authentication-Results`), `envelope_dkim` = **vrai** :
l'expéditeur est authentifié par l'installation elle-même, preuve au moins aussi forte qu'une
signature DKIM de son domaine ; `fn::mail_queue_dsn_wanted` rend donc l'avis dû (expéditeur vide :
aucun avis). Cet avis revient sur l'adresse de retour de l'envoi d'origine par la route locale,
qui la lit comme le port 25 (`BounceProcessor` : inscrit, remis dans la boîte du compte
expéditeur d'un dépôt authentifié). Mesures de la route locale (`OutboundMetrics`) :
`forwards_queued`, `forwards_limited`, `forwards_refused`, `returns_received` ; un transfert non
fait faute de limite y met aussi la sonde à « dégradé » une heure.

Mesures de la réception (`SmtpInboundHandler::snapshot`, aucune adresse) :
`messages_refused.backscatter`, `returns_received`, `returns_reports`, `returns_bounced`,
`returns_counted`, `returns_delivered`, `returns_discarded`, `forwards_queued`,
`forwards_limited`, `forwards_refused`. Sonde : `MailHealthCheck::with_reception`.

Nouvel essai sans doublon : un refus temporaire après la mise en file d'un transfert (panne d'un
second transfert, arrêt du nœud avant la réponse `250`) fait renvoyer le message par
l'expéditeur ; `fn::mail_submission_begin` retrouve alors l'envoi déjà en file sous la même clé
d'idempotence et le rend tel quel (`queued`), sans second envoi ni compteur ; un dépôt resté
`pending` (essai interrompu) est abandonné (compteurs rendus) puis refait. De même pour l'avis
d'un transfert repris avant `fn::mail_queue_dsn_done`.

Essais : `tests/it/returns.rs` (avis reçu sur `rp=` → `bounced`, événement une fois, avis remis
à l'expéditeur, nouvel essai sans doublon, réponse automatique remise, jeton inconnu et échu
`550 5.1.1` ; retour d'un envoi de module inscrit puis écarté ; rétrodiffusion refusée, accusé
de lecture et avis à expéditeur non vide acceptés, `backscatter_protection = false` ; transfert
envoyé au faux MX avec l'adresse de retour à jeton, contenu intact ; avis du transfert à
l'expéditeur SPF `pass`, aucun pour un expéditeur forgé ; limite des transferts et sonde ;
antivirus injoignable `451` et avis infecté `554` sans rien inscrire, aussi sur l'adresse de
retour d'un module ; transaction réessayée après la panne du second transfert : un transfert
par alias et une limite prise une fois ; envoi local vers deux alias transférés : copie locale,
destinataire extérieur servi, avis du transfert refusé remis à l'expéditeur local) ;
`tests/retours.test.surql` (adresse finale et d'origine, casse, avis dû d'un transfert repris
par `fn::mail_queue_dsn_pending`, clé d'idempotence exigée, transfert retrouvé sous la même clé
sans compteur, dépôt `pending` abandonné puis refait) ; `tests/file.test.surql` (avis retrouvé
sous la même clé) ; unitaires (`envelope_dkim`, rapport reconnu même illisible, `Return-Path`
retiré de la copie transférée).

## État actuel : `lyxal_mail::net`

| Élément | Rôle |
| :--- | :--- |
| `Session`, `ConnectionInfo`, `SessionLimits`, `TlsState`, `TlsInfo` | Ce que l'hôte remet à un protocole pour chaque connexion acceptée : flux, adresses (après PROXY), état TLS, délais, jeton d'arrêt du nœud, mémoire réservée |
| `SessionHandler`, `SessionEnd` | Ce qu'un protocole implémente (lots 5 à 10) |
| `TlsUpgrade`, `Session::start_tls` | Mise à niveau STARTTLS offerte par l'hôte (seul détenteur de `tokio-rustls`) ; refus de toute entrée lue avant la mise à niveau (`NetError::PipelinedBeforeTls` : injection de commandes en clair) ; implémentée par l'hôte (`HostTlsUpgrade` de `apps/lyxal-groupware`) |
| `MailProtocol`, `TlsMode`, `NetError` | Protocole et mode TLS d'une écoute ; erreurs du transport (internes : jamais renvoyées à un client ni écrites en base) |
| `ConnectionLimiter`, `InFlight` | Plafond de connexions simultanées d'une écoute ; place rendue à la libération (porté de Stalwart) |
| `IpRateLimiter`, `WindowLimit` | Limites par réseau à fenêtres fixes, trois niveaux (IPv4 `/32`, `/26`, `/21` ; IPv6 `/64`, `/48`, `/32`) ; fenêtre sans fin pour les connexions ouvertes ; nombre de réseaux suivis borné (transposé de Mox) |
| `AccountLimits`, `AccountGuard` | Limites par compte et par nœud, communes à IMAP, POP3, ManageSieve et DAV : opérations simultanées et rythme par minute. Le compte reste suivi une fenêtre après sa dernière connexion, puis est purgé ; 100 000 comptes au plus |
| `MemoryBudget`, `MemoryReservation`, `MemoryClass` | Réexportés de `lyxal_jmap::memory` : budget mémoire du processus en deux classes (messages reçus : réception SMTP, dépôt, `APPEND` ; lecture), plancher d'un quart par classe, réservations par pas de 64 Kio rendues à la libération, portée annulable ; la somme réservée ne dépasse jamais le budget (porté de Stalwart) |
| `refusal_line`, `RefusalReason` | Ligne de refus poli par protocole (`421` SMTP, `* BYE` IMAP, `-ERR` POP3, `BYE` ManageSieve), sans donnée du client |

Dépendances du module `net` : `tokio`, `tokio-util`, `async-trait`, `thiserror` ; aucun crate
Lyxal, aucune crate cryptographique.

Vérification : `cargo test -p lyxal_mail` (limiteur par réseau avec les cas d'essai de Mox
transposés, plafond rendu même sur annulation, budget mémoire dont une propriété `proptest`,
lignes de refus, mise à niveau STARTTLS refusée sur entrée déjà lue). L'usage réel (sockets,
runtime) est essayé par `cargo test -p lyxal-groupware`.

## État actuel : `lyxal_mail::dns` et `lyxal_mail::auth`

Contrôles employés par la session SMTP entrante (`lyxal_mail::smtp`).

| Élément | Rôle |
| :--- | :--- |
| `dns::MailResolver`, `DnsError`, `Answer` | Seule porte vers le DNS (TXT, MX, A, AAAA, PTR) ; « n'existe pas » et « aucun enregistrement » (définitifs) distingués de la panne (`temperror`) |
| `dns::HickoryResolver`, `DnsConfig` | `hickory-resolver` 0.26 sans DNSSEC ni DNS chiffré (décision S3), une instance par nœud ; serveurs du système ou liste explicite, délai (5 s) et essais (2) par requête, cache de 16 384 réponses, TTL bornés à 1 h (positifs) et 5 min (négatifs), fichier `hosts` non lu ; noms toujours interrogés comme noms complets |
| `dns::StaticResolver` | Résolveur des essais : réponses, pannes et délais simulés, compte des requêtes ; aucun essai n'interroge le vrai DNS |
| `auth::SpfVerifier` | SPF (RFC 7208) sur `MAIL FROM` (ou `postmaster@<HELO>`) et sur HELO ; macros ; 10 termes DNS, 2 réponses vides, 10 noms par `mx` / `ptr`, 20 s au plus ; domaines Unicode convertis en A-label (`idna`) |
| `auth::DkimVerifier` | DKIM (RFC 6376, 8301, 8463) : balises, clé `<s>._domainkey.<d>`, en-têtes de `h=` du bas vers le haut ; octets signés et vérification par `lyxal_crypto::dkim` ; 5 signatures au plus ; `rsa-sha1`, `h=` sans `From`, `i=` hors de `d=`, échéance passée, clé révoquée : `permerror` ; `t=` à plus de 5 min dans le futur : `neutral` ; `l=` plus court que le corps : `policy` ; clé `t=y` signalée (ignorée par DMARC) |
| `auth::DmarcVerifier`, `author_domains`, `DmarcDisposition` | DMARC (RFC 7489) pour chaque domaine de `From` (10 au plus) : `_dmarc.<domaine>` puis domaine d'organisation, alignement souple ou strict, `p`, `sp`, `pct` ; décision S6 : `reject` → refus, `quarantine` → « Junk », `temperror` avec `reject` → `451`, jamais de refus sur SPF ou DKIM seuls, `dmarc_enforce` faux → aucun effet ; le plus sévère de plusieurs domaines l'emporte |
| `auth::OrganizationalDomain`, `EmbeddedSuffixList`, `PublicSuffixList` | Domaine d'organisation : `EmbeddedSuffixList`, la « Public Suffix List » embarquée par la crate `psl` à version figée (décision S4 ; `=2.1.263`, liste du jour de sa publication ; noms en forme ASCII convertis pour la recherche) ; `PublicSuffixList`, liste au même format fournie par l'appelant (essais) |
| `auth::Iprev` | Nom inverse confirmé (RFC 8601 §3), informatif |
| `auth::AuthenticationResults`, `strip_forged_results` | En-tête `Authentication-Results` (RFC 8601) : `spf` (`smtp.mailfrom` : domaine seulement, `smtp.helo`), `dkim` (`header.d`, `header.s`, `header.b` sur 8 caractères), `dmarc` (`header.from`, `policy.dmarc`), `iprev` (`policy.iprev`) ; valeurs échappées, sans caractère de contrôle ; retrait des en-têtes reçus portant notre `authserv-id` |
| `auth::MessageHeaders` | Découpage brut de l'en-tête (champs, valeurs repliées, corps), syntaxe obsolète d'un espace avant `:` admise |

Vérification : `cargo test -p lyxal_mail` — cas de Mox transposés (SPF : macros, annexe A de la
RFC 7208, limites ; DMARC : recherche, alignement, `sp`, `pct`), corpus DKIM de `mail-auth` et
message signé de `lyxal_crypto`, messages signés par les clés de `lyxal_crypto` dans les quatre
canonicalisations, cas de la RFC 6376 §6.1, en-têtes `Authentication-Results`.

Oracle différentiel S2 (`tools/dkim_oracle/`, hors du workspace, lancé à la main le 25 novembre
2026 contre `mail-auth` 0.16.0, commit `c862df2`, sur son corpus `resources/dkim/` (6 messages),
le message signé de `lyxal_crypto` et 64 messages signés par les clés de `lyxal_crypto` puis
altérés ; 71 messages) : **(a) canonicalisation identique 71/71** (en-têtes et empreinte du corps,
`simple` et `relaxed`) ; **(b) même verdict 70/71**, mêmes mots 57/71. Écarts de mot (politique
propre à Lyxal, même verdict) : empreinte du corps fausse `fail` ici, `neutral` chez `mail-auth`
(13 messages) ; signature échue `permerror` ici, `neutral` chez `mail-auth` (corpus `005`). Seul
écart de verdict : le message signé de `lyxal_crypto` (`pass` ici, `fail` chez `mail-auth`) porte
un champ `SUBJECT :` (espace avant `:`, syntaxe obsolète de la RFC 5322 §4.5.8) ; `mail-auth`
compare le nom brut `SUBJECT ` à `Subject` de `h=` et ne signe pas le champ, alors que les
signatures de ce message ont été produites par OpenSSL avec une canonicalisation écrite depuis la
RFC (`lyxal_crypto/tools/check_dkim_fixtures.py`) : comportement de Lyxal conservé. Code de
sortie de l'outil : 1 (à cause de cet écart).

Le programme courrier, agendas et contacts (architecture, 23 lots, décisions F1 à F5 et P1 à P15
du CTO) est décrit par `implementation_plan.md` à la racine du dépôt. Chaque lot a son plan
détaillé, placé dans le crate qu'il modifie et supprimé une fois le lot fusionné.

## Objet

Module du Noyau Technique (SurrealQL et Rust) : un **serveur de courrier complet** pour les
identités et les organisations de Lyxal OS (décision F1).

| Partie | Contenu |
| :--- | :--- |
| Données et règles (SurrealQL) | Domaines, adresses, alias, listes, boîtes, messages (métadonnées, drapeaux, UID, numéros de modification, fils), quotas, file d'envoi et ses états, règles d'acceptation d'un destinataire, scripts Sieve, verdicts, journal des changements ; droits par organisation ; erreurs `MAIL_*` |
| Protocoles (Rust) | Sessions SMTP (réception, dépôt authentifié), envoi vers les serveurs destinataires, IMAP, POP3, ManageSieve, JMAP courrier |
| Authenticité et transport | SPF, DKIM, DMARC, ARC ; MTA-STS, DANE, TLS-RPT ; rapports DMARC reçus et émis — toute primitive cryptographique par `lyxal_crypto` |
| Filtrage | Filtres Sieve, anti-spam intégré (règles, listes DNS, classifieur FTRL par organisation, réputation, quarantaine), antivirus par `lyxal_storage` |
| Recherche | Texte des pièces jointes, index plein texte |
| Administration | Domaines, clés DKIM et rotation, contrôle des enregistrements DNS, file, quarantaine, certificats automatiques, configuration automatique des logiciels |

Les octets des messages (`.eml`) et des pièces jointes sont dans `lyxal_storage` : les tables
gardent une référence et des métadonnées. Les syntaxes des protocoles sont dans
[`lyxal_mail_proto`](../lyxal_mail_proto/README.md). Les ports sont écoutés par l'hôte dédié
`apps/lyxal-groupware` (décision P3), pas par `lyxal-server`.

## Licence

Le crate déclare `license = "AGPL-3.0-only"` dans son propre `Cargo.toml` (décision P2), et
non la licence `MIT OR Apache-2.0` du workspace : une grande partie de son code est portée de
Stalwart (`AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue). Les parties reprises de Mox
(MIT) et d'autres projets permissifs gardent leurs mentions (`LICENSES/` : texte de l'AGPL-3.0
et avis MIT de Mox). Aucun paquet du workspace sous licence permissive ne dépend de ce crate
(contrôle `scripts/ci/check_agpl_isolation.py`). Les fichiers et extraits de
Stalwart sous `LicenseRef-SEL` seule (licence Entreprise, propriétaire) ne sont jamais utilisés
(décision F5) : les fonctions correspondantes, dont les organisations multiples et leurs quotas,
sont écrites pour Lyxal sur `lyxal_auth` et `lyxal_storage`. Chaque élément porté est inscrit
dans [`SOURCES.md`](SOURCES.md). Les conséquences de licence sont traitées par le CTO
(décision F2).

## Lots du programme qui le construisent

| Lot | Apport à ce crate |
| :- | :--- |
| 0 — Cadre | Ce dossier, les sources figées, le tri du code propriétaire, les mesures de SurrealDB |
| 3 — Hôte et socle réseau (réalisé) | Squelette du module (`lyxal_mail::net`) ; écoutes supervisées, TLS implicite, STARTTLS, certificats rechargés à chaud et PROXY protocol dans `apps/lyxal-groupware` |
| 4 — Socle courrier (réalisé) | Modèle de données SurrealQL : domaines, adresses, alias, boîtes, messages, quotas, droits, erreurs, événements ; service Rust de dépôt et de lecture, chiffrement au repos (niveau A) par `lyxal_storage`, maintenance par `lyxal_scheduler` |
| 5 — Réception SMTP (réalisé) | Serveur SMTP entrant, SPF / DKIM / DMARC, antivirus, remise en boîte |
| 6 — Envoi (réalisé) | File par destination, envoi vers les MX, relais facultatif, route locale, dépôt authentifié, signature DKIM, avis de non-remise produits et reçus, adresses de retour, rétrodiffusion, transfert d'alias |
| 7 — Transport sûr et rapports | Rapports DMARC et TLS reçus (7a), MTA-STS (7b), rapports émis (7c), ARC (7d), DANE à l'envoi (7e), `REQUIRETLS` et `TLS-Required: No` (7f), réalisés |
| 8 — IMAP (réalisé) | Serveur IMAP4rev2 et rev1, extensions, recherche bornée, conformité `imaptest` |
| 9 — Recherche et POP3 (réalisé) | Index plein texte, texte des pièces jointes, `SORT`, `THREAD`, `ESORT`, POP3, conformité et mesures |
| 10 — Sieve (réalisé) | Interprète Sieve (`lyxal_mail_proto`), filtres à la réception, réponse d'absence, ManageSieve, conformité Pigeonhole et clients ManageSieve, mesures |
| 11 — Anti-spam | Règles, listes DNS, classifieur FTRL par organisation, réputation, quarantaine |
| 12 — JMAP courrier | Cœur JMAP, courrier, dépôt, push, blobs, quotas |
| 13 — Administration du courrier | Routes HTTP, certificats automatiques, configuration automatique |
| 21, 22 — Durcissement, essais réels, clôture | Fuzzing, charge, conformité, essais sur domaine et appareils réels, audit |

Les lots 1 (mots de passe d'application, dans `lyxal_auth` : réalisé) et 2 (extensions de
`lyxal_crypto`) sont des prérequis.

## Dépendances prévues

| Vers | Usage |
| :--- | :--- |
| `lyxal_mail_proto` | Syntaxes des protocoles, interprète Sieve, lecture MIME |
| `lyxal_core`, `lyxal_error`, `lyxal_surreal` | Entrées validées par le Core (§5.7.8), erreurs `MAIL_*`, wrappers `store.call_fn` |
| `lyxal_crypto` | TLS côté serveur, DKIM, ARC, DANE, ACME, chiffrement au repos — extensions validées lot par lot (décision P6) ; aucune crate crypto dans ce module |
| `lyxal_auth` | Identités, organisations, permissions `mail.*`, mots de passe d'application (décision P8) |
| `lyxal_storage` | Octets des messages et des pièces jointes, quotas, antivirus |
| `lyxal_secrets` | Clés DKIM privées, identifiants du relais sortant, clé du compte ACME, clés privées TLS (les adresses de retour sont à jeton rangé en base, sans secret : décision E20) |
| `lyxal_scheduler` | Purges, rapports, renouvellement des certificats, apprentissage anti-spam |
| `lyxal_infra` | Publication DNS des domaines (MX, SPF, DMARC, DKIM ; plus tard MTA-STS, TLS-RPT, TLSA) par son contrat public SurrealQL ; dépendance de manifeste seulement (licence permissive, sens AGPL → permissif) |
| `lyxal_event`, `lyxal_runtime` | Événements `mail.*`, module, workers supervisés, sondes de santé |
| Externes (accord de principe P7) | `mail-parser`, `mail-builder`, `mail-send`, `rustls` côté serveur, `hickory-resolver` (sans DNSSEC au lot 5, DNSSEC examiné au lot 7), `idna` ; `mail-auth` jamais (décision S1 : seul l'oracle hors du workspace en dépend) |

`lyxal_mail` ne dépend ni de `lyxal_notification`, ni de `lyxal_calendar`, ni de
`lyxal_contacts`. `lyxal_notification` consomme ses événements `mail.*` sans lien Cargo ;
`lyxal_calendar` dépose ses invitations par son contrat public de dépôt.

## Documents

* [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md) — études des sources (courrier, Proton) et mesures de SurrealDB.
* [`SOURCES.md`](SOURCES.md) — provenance : sources figées, rapport du tri du code propriétaire, éléments portés.
* [`ROADMAP.md`](ROADMAP.md) — lots à venir, chiffrement des boîtes, webmail et alias, essais réels à faire.
