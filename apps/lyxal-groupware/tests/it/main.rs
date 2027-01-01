//! Point d'entrée unique des tests d'intégration du crate.
//!
//! Chaque fichier de ce dossier est un module : Cargo produit un seul exécutable de tests
//! au lieu d'un par fichier (chaque exécutable embarque le moteur SurrealDB complet, et ici
//! aussi `lyxal-server`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod binary;
mod config;
mod dav;
#[allow(dead_code)]
#[path = "../../../../crates/lyxal_dav/tests/support/memory_store.rs"]
mod dav_store;
mod feeds;
mod http_port;
mod imap;
mod imaptest;
mod imip;
mod imip_received;
mod imip_software;
mod imports;
mod jmap;
mod jmap_contacts;
mod jmap_push;
mod jmap_push_load;
mod jmap_push_subscription;
mod jmap_search;
mod jmap_sieve;
mod jmap_software;
mod jmap_submission;
mod jmap_write;
mod jmaptest;
mod limits;
mod listeners;
mod mail_service;
mod managesieve;
mod mta_sts;
mod outbound;
mod person_sessions;
mod pop3;
mod pop3test;
mod proposals;
mod proxy;
mod reload;
mod scheduling;
mod shutdown;
mod smtp_reception;
mod starttls;
mod submission;
mod support;
mod tls;
mod two_hosts;
