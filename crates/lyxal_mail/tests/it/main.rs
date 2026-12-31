// SPDX-License-Identifier: AGPL-3.0-only

//! Point d'entrée unique des tests d'intégration du crate (un seul exécutable : chacun
//! embarque le moteur SurrealDB complet).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod absence;
mod antispam;
mod arc;
mod arc_suite;
mod dane;
mod delivery;
mod dns;
mod emitted;
mod health;
mod imap;
mod imap_index;
mod imap_load;
mod imap_search;
mod imap_sort;
mod imap_store;
mod imap_sync;
mod imap_thread;
mod index_load;
mod jmap_push;
mod jmap_sieve;
mod jmap_submission;
mod jmap_sync;
mod jmap_write;
mod keys;
mod keys_load;
mod managesieve;
mod measures;
mod measures_reports;
mod mox;
mod mta_sts;
mod outbound;
mod pop3;
mod quarantine;
mod queue;
mod reception;
mod reports;
mod requiretls;
mod returns;
mod sieve;
mod smtp;
mod smtp_load;
mod spam_learning;
mod support;
