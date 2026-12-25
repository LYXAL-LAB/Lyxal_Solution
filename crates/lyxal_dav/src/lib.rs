// SPDX-License-Identifier: AGPL-3.0-only

//! Formats des agendas et des contacts de Lyxal OS (Noyau Technique, licence `AGPL-3.0-only`).
//!
//! Crate **Rust pur, sans base de données, sans réseau, sans horloge et sans logique métier** :
//! il lit un texte venu d'un téléphone ou d'un import, et rend des types Lyxal. Il ne range rien
//! et ne décide d'aucun droit : cela appartient à `lyxal_calendar` et à `lyxal_contacts`.
//!
//! **État : sous-lots 14a (texte et iCalendar) et 14b (fuseaux et récurrences).**
//!
//! * [`text`] : lignes logiques et leur position dans le texte reçu ([`text::Source`]),
//!   paramètres, encodages, modification d'une seule ligne ([`text::Edit`]) ;
//! * [`ical`] : modèle, lecture bornée, écriture, règles d'une ressource CalDAV, découpage d'un
//!   import par `UID`, projection ;
//! * [`tz`] : fuseau que nomme un `TZID` (base IANA embarquée, noms de Windows, `VTIMEZONE` du
//!   fichier), `VTIMEZONE` à écrire ;
//! * [`recur`] : occurrences et alarmes d'une fenêtre, bornes d'une série.
//!
//! Trois règles tenues partout :
//!
//! 1. **le texte reçu n'est jamais réécrit** : [`ical::Calendar::source`] le rend à l'octet près,
//!    et [`ical::Calendar::apply`] ne change que les lignes désignées ;
//! 2. **tout est borné** : la lecture par [`Limits`] (une borne dépassée est une erreur), le calcul
//!    des répétitions par un [`Budget`] commun à la requête (épuisé, le résultat se dit
//!    incomplet) ;
//! 3. **rien n'est tu** : une anomalie acceptée est rendue en [`Diagnostic`]. Ni les erreurs, ni
//!    les diagnostics, ni les `Debug` ne contiennent un texte de l'utilisateur.
//!
//! Tout est synchrone : l'appelant exécute les lectures de plus de 64 Kio hors de la boucle
//! asynchrone.
//!
//! Provenance : voir `SOURCES.md`.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::string_slice
    )
)]

mod civil;
mod diagnostic;
mod error;
pub mod ical;
mod limits;
pub mod recur;
pub mod text;
pub mod tz;

pub use diagnostic::{Diagnostic, DiagnosticKind, Parsed};
pub use error::{DavFormatError, Limit, MalformedReason};
pub use limits::{Budget, Limits};
