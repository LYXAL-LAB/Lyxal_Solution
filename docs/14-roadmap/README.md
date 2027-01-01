# 🗺️ Feuilles de Route (Roadmaps) — Lyxal OS

Ce dossier regroupe les feuilles de route stratégiques et d'intégration transversales de la plateforme Lyxal OS.

## 📌 Documents Disponibles

1. **Intégration Transversale UI** :
   - [`ROADMAP_LYXAL_SPACE.md`](./ROADMAP_LYXAL_SPACE.md) — Intégration de `lyxal_catalogue` et `lyxal_pipeline_ingestion` dans la console unifiée LYXAL SPACE (Étapes A, B, C, D).

2. **Feuilles de Route des Modules** :
   - [`ROADMAP_NOYAU.md`](./ROADMAP_NOYAU.md) — Ordre de création des crates du noyau technique à créer (programme courrier, agendas et contacts : `lyxal_mail_proto`, `lyxal_mail`, `lyxal_jmap`, `lyxal_dav`, `lyxal_calendar`, `lyxal_contacts`, hôte `lyxal-groupware`).
   - [`PLAN_AGENDAS_CONTACTS.md`](./PLAN_AGENDAS_CONTACTS.md) — Plan d'ensemble des lots 14 à 19 (agendas et contacts, CalDAV et CardDAV), à valider par le CTO.
   - [`crates/lyxal_mail_proto/ROADMAP.md`](../../crates/lyxal_mail_proto/ROADMAP.md) — Syntaxes du courrier (créé au lot 4 : lecture MIME) : lots du programme, essais réels.
   - [`crates/lyxal_mail/ROADMAP.md`](../../crates/lyxal_mail/ROADMAP.md) — Serveur de courrier (à créer) : lots du programme, chiffrement des boîtes (niveaux A, B, C), webmail et alias à venir, essais réels.
   - [`crates/lyxal_jmap/ROADMAP.md`](../../crates/lyxal_jmap/ROADMAP.md) — Cœur de JMAP commun au courrier, aux agendas et aux contacts.
   - [`crates/lyxal_dav/ROADMAP.md`](../../crates/lyxal_dav/ROADMAP.md) — Formats des agendas et des contacts, puis socle WebDAV (lot 14 réalisé : iCalendar, fuseaux, récurrences, vCard et XML borné ; sous-lot 15a réalisé : grammaire de WebDAV) : lots du programme, essais réels.
   - [`crates/lyxal_calendar/ROADMAP.md`](../../crates/lyxal_calendar/ROADMAP.md) — Agendas et CalDAV : lots du programme, essais réels.
   - [`crates/lyxal_contacts/ROADMAP.md`](../../crates/lyxal_contacts/ROADMAP.md) — Contacts et CardDAV (à créer) : lots du programme, essais réels.
   - [`crates/lyxal_core/ROADMAP.md`](../../crates/lyxal_core/ROADMAP.md) — Bibliothèque standard SurrealQL (aucune étape prévue).
   - [`crates/lyxal_crypto/ROADMAP.md`](../../crates/lyxal_crypto/ROADMAP.md) — Audit de sécurité externe avant la première mise en production.
   - [`crates/lyxal_surreal/ROADMAP.md`](../../crates/lyxal_surreal/ROADMAP.md) — Transport SurrealDB (aucune étape prévue).
   - [`crates/lyxal_runtime/ROADMAP.md`](../../crates/lyxal_runtime/ROADMAP.md) — Reprise des migrations, retrait d'un module, coordination entre nœuds.
   - [`apps/lyxal-server/ROADMAP.md`](../../apps/lyxal-server/ROADMAP.md) — Authentification des clients, API des modules, hébergement des crates du noyau.
   - [`crates/lyxal_error/ROADMAP.md`](../../crates/lyxal_error/ROADMAP.md) — Observabilité, console, événements et fonctions à venir du moteur d'erreurs.
   - [`crates/lyxal_event/ROADMAP.md`](../../crates/lyxal_event/ROADMAP.md) — Métriques, exploitation de la dead letter, réglage automatique du moteur d'événements.
   - [`crates/lyxal_base/ROADMAP.md`](../../crates/lyxal_base/ROADMAP.md) — Référentiels de base (aucune étape prévue).
   - [`crates/lyxal_catalogue/ROADMAP.md`](../../crates/lyxal_catalogue/ROADMAP.md) — Substitutions, recherche avancée, historisation, catalogue intelligent.
   - [`crates/lyxal_pipeline_ingestion/ROADMAP.md`](../../crates/lyxal_pipeline_ingestion/ROADMAP.md) — Évolutions prévues du pipeline d'ingestion.

3. **Essais réels** :
   - [`PLAN_ESSAIS_REELS.md`](./PLAN_ESSAIS_REELS.md) — Comptes et moyens à préparer avant les essais réels (domaine, serveur, boîtes de courrier, fournisseurs de notifications, comptes d'essai des connecteurs), règles de sécurité et tableau de suivi.

4. **Socle Technique** :
   - [`SURREALDB_4.md`](./SURREALDB_4.md) — Passage à SurrealDB 4.0 : reporté, conditions pour le rouvrir, travail restant.

5. **Audits d'Architecture & Décisions Structurantes** :
   - [`docs/01-architecture/AUDIT_SURREALDB_RELATION_TABLES.md`](../01-architecture/AUDIT_SURREALDB_RELATION_TABLES.md) — Audit exhaustif des tables relationnelles SurrealDB (`TYPE NORMAL` vs `TYPE RELATION`).
