// SPDX-License-Identifier: AGPL-3.0-only

//! Courrier JMAP (RFC 8621), quotas (RFC 9425) et scripts Sieve (RFC 9661) : objets, arguments
//! propres à chaque méthode, filtres et tris. L'exécution appartient à `lyxal_mail`.

pub mod address;
pub mod blob;
pub mod body;
pub mod bound;
pub mod build;
pub mod decode;
pub mod draft;
pub mod email;
pub mod header;
pub mod highlight;
pub mod identity;
pub mod mailbox;
pub mod method;
pub mod preview;
pub mod quota;
pub mod search;
pub mod sieve;
pub mod snippet;
pub mod submission;
pub mod thread;
pub mod vacation;
