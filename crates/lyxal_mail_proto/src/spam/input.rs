// SPDX-License-Identifier: AGPL-3.0-only

//! Entrée de l'analyse anti-spam : session SMTP, enveloppe et résultats d'authentification.
//!
//! Écrit pour Lyxal OS (sous-lot 11a) : remplace les types de `mail-auth` et de la session
//! SMTP de Stalwart (`SpamFilterInput`) par des valeurs simples remises par l'appelant
//! (`lyxal_mail`), qui a déjà vérifié SPF, DKIM, ARC, DMARC et le nom inverse au lot 5.

use std::{
    net::{IpAddr, Ipv4Addr},
    time::Instant,
};

/// Résultat SPF (RFC 7208 §2.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpfResult {
    /// `pass`.
    Pass,
    /// `fail`.
    Fail,
    /// `softfail`.
    SoftFail,
    /// `neutral`.
    Neutral,
    /// `temperror`.
    TempError,
    /// `permerror`.
    PermError,
    /// `none`.
    None,
}

/// Résultat d'une signature DKIM ou d'une chaîne ARC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DkimResult {
    /// Signature valide.
    Pass,
    /// Signature fausse.
    Fail,
    /// Erreur permanente (signature ou clé mal formée).
    PermError,
    /// Erreur temporaire (DNS).
    TempError,
    /// Résultat neutre.
    Neutral,
    /// Aucune signature.
    None,
}

/// Résultat DMARC (RFC 7489).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmarcResult {
    /// Alignement réussi.
    Pass,
    /// Échec.
    Fail,
    /// Erreur temporaire.
    TempError,
    /// Politique illisible.
    PermError,
    /// Aucune politique.
    None,
}

/// Politique DMARC publiée par le domaine de l'auteur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DmarcPolicy {
    /// `p=none`.
    None,
    /// `p=quarantine`.
    Quarantine,
    /// `p=reject`.
    Reject,
    /// Politique absente ou illisible.
    Unspecified,
}

/// Résultat du contrôle du nom inverse (RFC 8601 §3 `iprev`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IprevResult {
    /// Nom inverse confirmé.
    Pass,
    /// Nom inverse absent ou non confirmé.
    Fail,
    /// Erreur temporaire.
    TempError,
    /// Erreur permanente.
    PermError,
    /// Contrôle non fait.
    None,
}

/// Signature DKIM vérifiée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DkimSignature<'x> {
    /// Domaine signataire (`d=`).
    pub domain: &'x str,
    /// Résultat.
    pub result: DkimResult,
}

/// Entrée de l'analyse : tout ce que le crate ne lit pas dans le message.
#[derive(Debug, Clone)]
pub struct SpamInput<'x> {
    /// Adresse du client SMTP.
    pub remote_ip: IpAddr,
    /// Nom annoncé par `EHLO`.
    pub ehlo_domain: Option<&'x str>,
    /// Identité authentifiée (dépôt), absente au port 25.
    pub authenticated_as: Option<&'x str>,
    /// Session chiffrée.
    pub is_tls: bool,
    /// Expéditeur de l'enveloppe (`MAIL FROM`, vide pour un avis).
    pub env_from: &'x str,
    /// Paramètre `SMTPUTF8` de `MAIL FROM`.
    pub env_from_smtputf8: bool,
    /// Paramètre `BODY=8BITMIME` ou `BODY=BINARYMIME` de `MAIL FROM`.
    pub env_from_8bit: bool,
    /// Destinataires de l'enveloppe, tels que reçus.
    pub env_rcpt_to: Vec<&'x str>,
    /// SPF de `MAIL FROM`.
    pub spf_mail_from: Option<SpfResult>,
    /// SPF du nom `EHLO`.
    pub spf_ehlo: Option<SpfResult>,
    /// Signatures DKIM vérifiées.
    pub dkim: Vec<DkimSignature<'x>>,
    /// Chaîne ARC.
    pub arc: Option<DkimResult>,
    /// DMARC.
    pub dmarc: Option<DmarcResult>,
    /// Politique DMARC du domaine de l'auteur.
    pub dmarc_policy: Option<DmarcPolicy>,
    /// Contrôle du nom inverse.
    pub iprev: Option<IprevResult>,
    /// Premier nom inverse du client.
    pub iprev_ptr: Option<&'x str>,
    /// Heure de réception (secondes depuis l'époque Unix) : aucune horloge lue par le crate.
    pub received_at: i64,
    /// Domaines servis par l'installation (domaines de confiance, comme Stalwart).
    pub local_domains: Vec<&'x str>,
    /// Message reçu sur une adresse piège (`SPAM_TRAP`).
    pub spam_trap: bool,
    /// Route locale entre organisations (décision J12) : ni contrôle d'adresse IP, ni `EHLO`, ni
    /// question DNS.
    pub local_route: bool,
    /// Échéance de l'analyse (temps 1 et 3, hors DNS ; réglage `analysis_deadline_ms`) :
    /// passée, l'analyse s'arrête entre deux étapes ou deux règles, garde les étiquettes déjà
    /// posées et [`Tags::timed_out`](super::Tags::timed_out) est vrai.
    pub deadline: Option<Instant>,
}

impl Default for SpamInput<'_> {
    fn default() -> Self {
        SpamInput {
            remote_ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
            ehlo_domain: None,
            authenticated_as: None,
            is_tls: true,
            env_from: "",
            env_from_smtputf8: false,
            env_from_8bit: false,
            env_rcpt_to: Vec::new(),
            spf_mail_from: None,
            spf_ehlo: None,
            dkim: Vec::new(),
            arc: None,
            dmarc: None,
            dmarc_policy: None,
            iprev: None,
            iprev_ptr: None,
            received_at: 0,
            local_domains: Vec::new(),
            spam_trap: false,
            local_route: false,
            deadline: None,
        }
    }
}

impl SpamInput<'_> {
    pub(crate) fn has_8bit_flags(&self) -> bool {
        self.env_from_smtputf8 || self.env_from_8bit
    }
}
