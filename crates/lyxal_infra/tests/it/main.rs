//! Essais d'intégration de `lyxal_infra` sur le moteur SurrealDB embarqué : chaque appel typé
//! d'`InfraStore` exercé sur une base où le module est installé (session système) ; passe de réconciliation contre
//! le faux fournisseur Scaleway ; passe d'inventaire (adresses IP, serveurs, nom inverse) ;
//! handlers des tâches du planificateur et planifications ; essais réels sur Scaleway, ignorés
//! par défaut (`live`).

mod inventory;
mod live;
mod reconcile;
mod store;
mod support;
mod tasks;
