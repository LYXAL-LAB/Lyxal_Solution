//! Essais d'intégration de `lyxal_infra` sur le moteur SurrealDB embarqué : chaque appel typé
//! d'`InfraStore` exercé sur une base où le module est installé (session système) ; passe de réconciliation contre
//! le faux fournisseur Scaleway ; handlers des tâches du planificateur et planifications.

mod reconcile;
mod store;
mod support;
mod tasks;
