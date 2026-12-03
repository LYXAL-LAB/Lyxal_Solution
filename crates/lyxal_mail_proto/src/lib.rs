// SPDX-License-Identifier: AGPL-3.0-only

//! Syntaxes du courrier de Lyxal OS (Noyau Technique, licence `AGPL-3.0-only`).
//!
//! Crate **Rust pur, sans base de données ni logique métier** : il lit les langages du courrier
//! et rend des types Lyxal, rien d'autre. Il n'écoute aucun port, n'ouvre aucune session, ne
//! touche pas à SurrealDB et ne décide d'aucune règle : tout cela appartient à `lyxal_mail`.
//!
//! **État : sous-lots 10a (interprète Sieve) et 10d (syntaxe ManageSieve) du programme
//! courrier ; lot 9 réalisé.** Dix modules :
//!
//! * [`mime`] (lot 4) : lecture d'un message par la bibliothèque `mail-parser` et projection en
//!   types Lyxal (enveloppe, structure MIME avec positions, clés de fil, sujet de base), sous des
//!   limites d'imbrication, de parties et d'adresses ;
//! * [`smtp`] : syntaxe SMTP côté serveur (lot 5 : commandes, paramètres, découpage strict des
//!   lignes, `DATA` et `BDAT` avec refus des fins de ligne isolées, réponses et codes étendus ;
//!   lot 6 : `AUTH PLAIN` et `AUTH LOGIN`, paramètres DSN et `AUTH=`) et côté client (lot 6 :
//!   réponses, extensions de `EHLO`, commandes, bourrage de `DATA` en flux) ;
//! * [`imap`] (lot 8) : syntaxe IMAP4rev2 et IMAP4rev1 côté serveur, portée de Stalwart
//!   `imap-proto` (récepteur borné, analyseurs des commandes, écriture des réponses, UTF-7
//!   modifié, dates) ;
//! * [`dsn`] (lot 6) : écriture et lecture des avis de non-remise (RFC 3464, 6522, 6533) ;
//! * [`sasl`] (lot 8) : lecture SASL commune aux protocoles (éléments de l'échange, `PLAIN`),
//!   sortie de `smtp::auth` pour servir aussi `AUTHENTICATE` d'IMAP ;
//! * [`text`] (lot 9) : termes de l'index plein texte d'un message et d'un critère de recherche
//!   (découpage en mots, normalisation, langue, racines, préfixes ; pièces jointes au 9c), sans
//!   clé ni jeton ;
//! * [`extract`] (sous-lot 9c) : texte des pièces jointes (PDF non chiffrés, Office Open XML,
//!   OpenDocument, EPUB, RTF), porté de Stalwart `text-extract`, dans des bornes de taille, de
//!   décompression, d'imbrication et de temps ;
//! * [`pop3`] (sous-lot 9e) : syntaxe POP3 côté serveur, portée de Stalwart `pop3` (récepteur
//!   des lignes bornées, réponses, bourrage des points en flux, filtre de `TOP`) ;
//! * [`sieve`] (sous-lot 10a) : interprète Sieve porté de Stalwart `sieve` sans `unsafe`
//!   (compilation sous un profil d'extensions et des bornes, exécution pas à pas sous une
//!   échéance, demandes à l'appelant, actions possédées) ;
//! * [`managesieve`] (sous-lot 10d) : syntaxe ManageSieve côté serveur, portée de Stalwart
//!   `managesieve` (récepteur des commandes borné, chaînes et littéraux `{n+}`, réponse SASL,
//!   écriture des réponses, codes et capacités).
//!
//! Les rapports DMARC et TLS et les types JMAP arrivent aux lots 7 et 12.
//!
//! Le crate ne chiffre rien et ne lit aucune clé ; ses types ne supposent jamais que le contenu
//! d'un message est lisible par le serveur au-delà de ce que l'appelant lui remet.
//!
//! Provenance : voir `SOURCES.md`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod dsn;
pub mod extract;
pub mod imap;
pub mod managesieve;
pub mod mime;
pub mod pop3;
pub mod sasl;
pub mod sieve;
pub mod smtp;
pub mod text;
