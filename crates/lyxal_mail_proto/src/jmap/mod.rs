// SPDX-License-Identifier: AGPL-3.0-only

//! Syntaxe JMAP, sans base, réseau ni horloge (sous-lot 12b).
//!
//! * [`core`] : cœur (RFC 8620), trames WebSocket (RFC 8887) et clé VAPID (RFC 9749). Il ne sait
//!   rien du courrier : les agendas et les contacts (lot 20) s'en serviront ;
//! * [`mail`] : courrier (RFC 8621), quotas (RFC 9425) et scripts Sieve (RFC 9661).
//!
//! Écrit pour Lyxal OS d'après les RFC, sans code repris.
//!
//! Déroulement d'une requête, vu de l'appelant :
//!
//! 1. [`core::request::Request::parse`] lit le corps sous bornes ;
//! 2. pour chaque appel, [`core::pointer::resolve_references`] remplace les arguments `#x` par les
//!    résultats des appels déjà faits, puis [`core::fields::Fields`] et les types de `mail` lisent
//!    les arguments ;
//! 3. les réponses de [`core::method`] sont remises à [`core::request::Response`].
//!
//! Aucune valeur reçue ne figure dans une erreur ni dans une trace `Debug` d'un type qui porte des
//! données personnelles.

pub mod core;
pub mod mail;
