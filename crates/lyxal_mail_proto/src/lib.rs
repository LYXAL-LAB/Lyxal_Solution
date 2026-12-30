// SPDX-License-Identifier: AGPL-3.0-only

//! Syntaxes du courrier de Lyxal OS (Noyau Technique, licence `AGPL-3.0-only`).
//!
//! Crate **Rust pur, sans base de données ni logique métier** : il lit les langages du courrier
//! et rend des types Lyxal, rien d'autre. Il n'écoute aucun port, n'ouvre aucune session, ne
//! touche pas à SurrealDB et ne décide d'aucune règle : tout cela appartient à `lyxal_mail`.
//!
//! **État : sous-lot 12b (syntaxe JMAP) du programme courrier.** Quatorze modules :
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
//!   écriture des réponses, codes et capacités) ;
//! * [`report`] (sous-lot 7a) : lecture des rapports DMARC agrégés (XML) et TLS SMTP (JSON)
//!   reçus, portée de Stalwart `smtp-report`, joints en clair, en gzip ou en ZIP, dans des
//!   bornes de taille, de décompression, de lignes, d'imbrication, de texte et de temps ;
//! * [`tls_policy`] (sous-lot 7b) : syntaxe de MTA-STS (RFC 8461) : enregistrement TXT
//!   `_mta-sts`, fichier de politique, motifs `mx`, écrit pour Lyxal sur le modèle de Mox ;
//! * [`spam`] (sous-lot 11a) : moteur d'analyse anti-spam porté de Stalwart `spam-filter` sans
//!   `unsafe` ni réseau (analyses, sous-ensemble du moteur d'expressions, règles et listes
//!   embarquées de `stalwartlabs/spam-filter` v3.0.8, score et verdict) ; les requêtes DNS sont
//!   des questions bornées remises à l'appelant ;
//! * [`jmap`] (sous-lot 12b) : syntaxe JMAP écrite pour Lyxal d'après les RFC 8620, 8621, 8887,
//!   9425, 9661 et 9749 : cœur neutre (requêtes, références, erreurs, `PatchObject`,
//!   notifications, trames WebSocket) et courrier (objets, filtres, découpage du corps,
//!   construction d'un message).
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
pub mod jmap;
pub mod managesieve;
pub mod mime;
pub mod pop3;
pub mod report;
pub mod sasl;
pub mod sieve;
pub mod smtp;
pub mod spam;
pub mod text;
pub mod tls_policy;
