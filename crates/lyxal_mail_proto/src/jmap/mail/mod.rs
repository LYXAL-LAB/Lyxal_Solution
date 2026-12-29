// SPDX-License-Identifier: AGPL-3.0-only

//! Courrier JMAP (RFC 8621), quotas (RFC 9425) et scripts Sieve (RFC 9661) : objets, arguments
//! propres à chaque méthode, filtres et tris. L'exécution appartient à `lyxal_mail`.

pub mod address;
pub mod blob;
//TODO pub mod body;
//TODO pub mod build;
//TODO pub mod draft;
//TODO pub mod email;
//TODO pub mod header;
pub mod identity;
pub mod mailbox;
pub mod method;
pub mod quota;
//TODO pub mod search;
pub mod sieve;
pub mod snippet;
pub mod submission;
pub mod thread;
pub mod vacation;
