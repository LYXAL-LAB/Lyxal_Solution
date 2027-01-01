// SPDX-License-Identifier: AGPL-3.0-only

//! Formats des agendas et des contacts de Lyxal OS (Noyau Technique, licence `AGPL-3.0-only`).
//!
//! Crate **Rust pur, sans base de données, sans réseau, sans horloge et sans logique métier** :
//! il lit un texte venu d'un téléphone ou d'un import, et rend des types Lyxal. Il ne range rien
//! et ne décide d'aucun droit : cela appartient à `lyxal_calendar` et à `lyxal_contacts`.
//!
//! * [`text`] : lignes logiques et leur position dans le texte reçu ([`text::Source`]),
//!   paramètres, encodages, modification d'une seule ligne ([`text::Edit`]) ;
//! * [`ical`] : modèle, lecture bornée, écriture, règles d'une ressource CalDAV, découpage d'un
//!   import par `UID`, projection ;
//! * [`tz`] : fuseau que nomme un `TZID` (base IANA embarquée, noms de Windows, `VTIMEZONE` du
//!   fichier, décalage écrit dans le nom), `VTIMEZONE` à écrire ;
//! * [`recur`] : occurrences et alarmes d'une fenêtre, bornes d'une série ;
//! * [`vcard`] : cartes 2.1, 3.0 et 4.0 lues, conversion vers la 3.0 ou la 4.0 à la lecture,
//!   projection d'un contact ;
//! * [`jscontact`] : une carte vue et modifiée en JSContact, chaque écriture relue ; [`json`] porte
//!   les règles communes de ces objets JSON (bornes, erreurs, patchs, contenus joints) ;
//! * [`jscalendar`] : un événement vu en JSCalendar, série et exceptions comprises ;
//! * [`itip`] : invitations (messages à envoyer, message reçu), sans réseau ni base ;
//! * [`query`] : mots cherchés et conditions jugées avec ou sans le texte ;
//! * [`xml`] : lecteur et écrivain XML bornés ;
//! * [`webdav`] : requêtes, en-têtes et réponses de WebDAV, lus et écrits sans rien exécuter.
//!
//! Trois règles tenues partout :
//!
//! 1. **le texte reçu n'est jamais réécrit** : [`text::Source`] le rend à l'octet près, et une
//!    édition ne change que les lignes désignées ;
//! 2. **tout est borné** : la lecture par [`Limits`] et [`xml::XmlLimits`] (une borne dépassée est une erreur), le calcul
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

mod address;
mod civil;
mod diagnostic;
mod error;
pub mod ical;
pub mod itip;
pub mod jscalendar;
pub mod jscontact;
pub mod json;
mod limits;
mod names;
mod percent;
pub mod query;
pub mod recur;
pub mod text;
pub mod tz;
pub mod vcard;
pub mod webdav;
pub mod xml;

pub use address::Address;
pub use diagnostic::{Diagnostic, DiagnosticKind, Parsed};
pub use error::{DavFormatError, Limit, MalformedReason};
pub use limits::{Budget, Limits};
