// SPDX-License-Identifier: AGPL-3.0-only

//! Syntaxe JMAP du courrier (RFC 8621), des quotas (RFC 9425) et des scripts Sieve (RFC 9661), sans
//! base, réseau ni horloge (sous-lot 12b). Le cœur commun est dans [`lyxal_jmap`].
//!
//! Écrit pour Lyxal OS d'après les RFC, sans code repris.
//!
//! Déroulement d'une requête, vu de l'appelant :
//!
//! 1. [`lyxal_jmap::request::Request::parse`] lit le corps sous bornes ;
//! 2. pour chaque appel, [`lyxal_jmap::pointer::resolve_references`] remplace les arguments `#x` par les
//!    résultats des appels déjà faits, puis [`lyxal_jmap::fields::Fields`] et les types de `mail` lisent
//!    les arguments ;
//! 3. les réponses de [`lyxal_jmap::method`] sont remises à [`lyxal_jmap::request::Response`].
//!
//! Aucune valeur reçue ne figure dans une erreur ni dans une trace `Debug` d'un type qui porte des
//! données personnelles.

pub mod mail;
