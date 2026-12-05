/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 7a du programme courrier) : porté de Stalwart `smtp-report`
// (`src/dmarc/mod.rs` et `src/dmarc/parse.rs`, commit 3adead9, option AGPL de la double licence) ;
// lecture seule (écriture : sous-lot 7c) ; types de `mail-auth` (`Policy`, `Alignment`) remplacés
// par des types Lyxal ; `serde`, extensions, `version`, `generator`, `np`, `discovery_method`,
// `testing` et `fo` non repris ; `pct` de la RFC 7489 lu ; bornes ajoutées (lignes, profondeur,
// longueur d'un texte, échéance) ; écart de lecture : une valeur trop longue ou une imbrication
// trop profonde refuse le document ([`ReportError::Limits`]) ; blancs gardés autour des
// références d'entité (`Exemple &amp; Fils`), la valeur entière étant rognée.

//! Rapports DMARC agrégés (RFC 7489 annexe C, RFC 9990) : lecture du document XML `feedback`.
//!
//! [`AggregateReport::parse_xml`] lit un document, avec ou sans espace de noms par défaut ; les
//! éléments inconnus sont sautés ; une valeur non reconnue prend la valeur de repli documentée
//! sur chaque champ (variante `Unspecified` ou `Other`, ou `None`).

use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;
use quick_xml::XmlVersion;
use std::borrow::Cow;
use std::io::BufRead;
use std::net::IpAddr;
use std::str::FromStr;
use std::time::Instant;

use super::{ReportError, ReportLimits};

/// Période couverte par un rapport (élément `date_range`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DateRange {
    /// Début, en secondes depuis l'époque Unix (`begin`).
    pub begin: u64,
    /// Fin, en secondes depuis l'époque Unix (`end`).
    pub end: u64,
}

/// Organisation qui rapporte (élément `report_metadata`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportMetadata {
    /// Nom de l'organisation (`org_name`).
    pub org_name: String,
    /// Adresse de contact (`email`).
    pub email: String,
    /// Autre contact (`extra_contact_info`).
    pub extra_contact_info: Option<String>,
    /// Identifiant du rapport chez l'organisation (`report_id`).
    pub report_id: String,
    /// Période (`date_range`).
    pub date_range: DateRange,
}

/// Politique DMARC (`p`, `sp`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Policy {
    /// `none`.
    None,
    /// `quarantine`.
    Quarantine,
    /// `reject`.
    Reject,
    /// Élément absent ou valeur non reconnue.
    #[default]
    Unspecified,
}

impl Policy {
    /// Mot de la politique, `None` pour [`Policy::Unspecified`].
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            Policy::None => Some("none"),
            Policy::Quarantine => Some("quarantine"),
            Policy::Reject => Some("reject"),
            Policy::Unspecified => None,
        }
    }
}

/// Mode d'alignement (`adkim`, `aspf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Relâché (`r`).
    Relaxed,
    /// Strict (`s`).
    Strict,
}

impl Alignment {
    /// Lettre du mode (`r`, `s`).
    pub fn as_str(self) -> &'static str {
        match self {
            Alignment::Relaxed => "r",
            Alignment::Strict => "s",
        }
    }
}

/// Politique publiée par le domaine (élément `policy_published`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PolicyPublished {
    /// Domaine dont la politique a été appliquée (`domain`).
    pub domain: String,
    /// Alignement DKIM (`adkim`) ; `None` si absent ou non reconnu.
    pub adkim: Option<Alignment>,
    /// Alignement SPF (`aspf`) ; `None` si absent ou non reconnu.
    pub aspf: Option<Alignment>,
    /// Politique du domaine (`p`).
    pub p: Policy,
    /// Politique des sous-domaines (`sp`).
    pub sp: Policy,
    /// Pourcentage échantillonné (`pct`, RFC 7489 ; 0 à 100) ; `None` si absent ou hors bornes.
    pub pct: Option<u8>,
}

/// Action appliquée aux messages d'une ligne (`disposition` de `policy_evaluated`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Disposition {
    /// Aucune (`none`).
    None,
    /// Accepté (`pass`, RFC 9990).
    Pass,
    /// Mis en quarantaine (`quarantine`).
    Quarantine,
    /// Refusé (`reject`).
    Reject,
    /// Élément absent ou valeur non reconnue.
    #[default]
    Unspecified,
}

impl Disposition {
    /// Mot de l'action (`unspecified` pour une valeur absente ou non reconnue).
    pub fn as_str(self) -> &'static str {
        match self {
            Disposition::None => "none",
            Disposition::Pass => "pass",
            Disposition::Quarantine => "quarantine",
            Disposition::Reject => "reject",
            Disposition::Unspecified => "unspecified",
        }
    }
}

/// Résultat aligné d'un mécanisme (`dkim`, `spf` de `policy_evaluated`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DmarcStatus {
    /// Réussi et aligné (`pass`).
    Pass,
    /// Échoué ou non aligné (`fail`).
    Fail,
    /// Élément absent ou valeur non reconnue.
    #[default]
    Unspecified,
}

impl DmarcStatus {
    /// Mot du résultat (`unspecified` pour une valeur absente ou non reconnue).
    pub fn as_str(self) -> &'static str {
        match self {
            DmarcStatus::Pass => "pass",
            DmarcStatus::Fail => "fail",
            DmarcStatus::Unspecified => "unspecified",
        }
    }
}

/// Raison d'une action différente de la politique publiée (`type` de `reason`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PolicyOverride {
    /// `local_policy`.
    LocalPolicy,
    /// `mailing_list`.
    MailingList,
    /// `policy_test_mode`.
    PolicyTestMode,
    /// `trusted_forwarder`.
    TrustedForwarder,
    /// `other`, ou valeur absente ou non reconnue (`forwarded`, `sampled_out` de la RFC 7489).
    #[default]
    Other,
}

impl PolicyOverride {
    /// Mot de la raison.
    pub fn as_str(self) -> &'static str {
        match self {
            PolicyOverride::LocalPolicy => "local_policy",
            PolicyOverride::MailingList => "mailing_list",
            PolicyOverride::PolicyTestMode => "policy_test_mode",
            PolicyOverride::TrustedForwarder => "trusted_forwarder",
            PolicyOverride::Other => "other",
        }
    }
}

/// Raison d'une dérogation (élément `reason`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PolicyOverrideReason {
    /// Sorte (`type`).
    pub kind: PolicyOverride,
    /// Commentaire libre (`comment`).
    pub comment: Option<String>,
}

/// Résultat de la politique appliquée à une ligne (élément `policy_evaluated`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PolicyEvaluated {
    /// Action (`disposition`).
    pub disposition: Disposition,
    /// DKIM aligné (`dkim`).
    pub dkim: DmarcStatus,
    /// SPF aligné (`spf`).
    pub spf: DmarcStatus,
    /// Raisons des dérogations.
    pub reason: Vec<PolicyOverrideReason>,
}

/// Source et nombre des messages d'une ligne (élément `row`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Row {
    /// Adresse IP d'envoi (`source_ip`) ; `None` si absente ou illisible.
    pub source_ip: Option<IpAddr>,
    /// Nombre de messages (`count`).
    pub count: u32,
    /// Politique appliquée (`policy_evaluated`).
    pub policy_evaluated: PolicyEvaluated,
}

/// Identifiants des messages d'une ligne (élément `identifiers`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identifiers {
    /// Domaine du destinataire de l'enveloppe (`envelope_to`).
    pub envelope_to: Option<String>,
    /// Domaine de l'expéditeur de l'enveloppe (`envelope_from`).
    pub envelope_from: String,
    /// Domaine du champ `From` (`header_from`).
    pub header_from: String,
}

/// Résultat d'une signature DKIM (`result` de `auth_results/dkim`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DkimStatus {
    /// `none` (aussi pour une valeur absente ou non reconnue).
    #[default]
    None,
    /// `pass`.
    Pass,
    /// `fail`.
    Fail,
    /// `policy`.
    Policy,
    /// `neutral`.
    Neutral,
    /// `temperror`.
    TempError,
    /// `permerror`.
    PermError,
}

impl DkimStatus {
    /// Mot du résultat.
    pub fn as_str(self) -> &'static str {
        match self {
            DkimStatus::None => "none",
            DkimStatus::Pass => "pass",
            DkimStatus::Fail => "fail",
            DkimStatus::Policy => "policy",
            DkimStatus::Neutral => "neutral",
            DkimStatus::TempError => "temperror",
            DkimStatus::PermError => "permerror",
        }
    }
}

/// Résultat brut d'une signature DKIM (élément `dkim` de `auth_results`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DkimAuthResult {
    /// Domaine signataire (`domain`).
    pub domain: String,
    /// Sélecteur (`selector`).
    pub selector: String,
    /// Résultat (`result`).
    pub result: DkimStatus,
    /// Détail lisible (`human_result`).
    pub human_result: Option<String>,
}

/// Identité contrôlée par SPF (`scope`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SpfScope {
    /// `helo` (RFC 7489).
    Helo,
    /// `mfrom`.
    MailFrom,
    /// Élément absent ou valeur non reconnue.
    #[default]
    Unspecified,
}

impl SpfScope {
    /// Mot de l'identité (`unspecified` pour une valeur absente ou non reconnue).
    pub fn as_str(self) -> &'static str {
        match self {
            SpfScope::Helo => "helo",
            SpfScope::MailFrom => "mfrom",
            SpfScope::Unspecified => "unspecified",
        }
    }
}

/// Résultat d'un contrôle SPF (`result` de `auth_results/spf`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SpfStatus {
    /// `none` (aussi pour une valeur absente ou non reconnue).
    #[default]
    None,
    /// `neutral`.
    Neutral,
    /// `pass`.
    Pass,
    /// `fail`.
    Fail,
    /// `softfail`.
    SoftFail,
    /// `temperror`.
    TempError,
    /// `permerror`.
    PermError,
}

impl SpfStatus {
    /// Mot du résultat.
    pub fn as_str(self) -> &'static str {
        match self {
            SpfStatus::None => "none",
            SpfStatus::Neutral => "neutral",
            SpfStatus::Pass => "pass",
            SpfStatus::Fail => "fail",
            SpfStatus::SoftFail => "softfail",
            SpfStatus::TempError => "temperror",
            SpfStatus::PermError => "permerror",
        }
    }
}

/// Résultat brut d'un contrôle SPF (élément `spf` de `auth_results`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpfAuthResult {
    /// Domaine contrôlé (`domain`).
    pub domain: String,
    /// Identité contrôlée (`scope`).
    pub scope: SpfScope,
    /// Résultat (`result`).
    pub result: SpfStatus,
    /// Détail lisible (`human_result`).
    pub human_result: Option<String>,
}

/// Résultats bruts d'une ligne, avant alignement (élément `auth_results`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AuthResults {
    /// Résultats DKIM.
    pub dkim: Vec<DkimAuthResult>,
    /// Résultats SPF.
    pub spf: Vec<SpfAuthResult>,
}

/// Ligne d'un rapport : messages d'une même source et de mêmes identifiants (élément `record`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    /// Source, nombre et politique appliquée (`row`).
    pub row: Row,
    /// Identifiants (`identifiers`).
    pub identifiers: Identifiers,
    /// Résultats bruts (`auth_results`).
    pub auth_results: AuthResults,
}

/// Rapport DMARC agrégé (élément `feedback`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AggregateReport {
    /// Organisation qui rapporte et période (`report_metadata`).
    pub report_metadata: ReportMetadata,
    /// Politique publiée (`policy_published`).
    pub policy_published: PolicyPublished,
    /// Lignes (`record`).
    pub records: Vec<Record>,
}

/// Bornes de lecture d'un document.
struct Bounds {
    max_text: usize,
    max_depth: usize,
    max_records: usize,
    deadline: Option<Instant>,
}

impl AggregateReport {
    /// Lit un document XML de rapport agrégé, dans les bornes de `limits` et avant `deadline`.
    ///
    /// # Errors
    ///
    /// [`ReportError::Parse`] pour un XML mal formé, une racine autre que `feedback` ou un
    /// élément `report_metadata` ou `policy_published` absent ; [`ReportError::Limits`] au-delà
    /// des lignes, de la profondeur ou de la longueur d'un texte ; [`ReportError::Timeout`]
    /// après l'échéance.
    pub fn parse_xml(
        report: &[u8],
        limits: &ReportLimits,
        deadline: Option<Instant>,
    ) -> Result<Self, ReportError> {
        let bounds = Bounds {
            max_text: limits.max_text_bytes,
            max_depth: limits.max_xml_depth,
            max_records: limits.max_dmarc_records,
            deadline,
        };
        Self::parse_xml_document(report, &bounds)
    }

    fn parse_xml_document(report: &[u8], bounds: &Bounds) -> Result<Self, ReportError> {
        let mut report_metadata = None;
        let mut policy_published = None;
        let mut records = Vec::new();

        let mut reader = Reader::from_reader(report);
        reader.config_mut().trim_text(false);

        let mut buf = Vec::with_capacity(128);
        let mut found_feedback = false;

        while let Some(tag) = reader.next_tag(&mut buf)? {
            let name = tag.name();
            if found_feedback {
                hashify::fnc_map!(name.0.as_bytes(),
                    b"report_metadata" => {
                        report_metadata = Some(ReportMetadata::parse(&mut reader, &mut buf, bounds)?);
                    },
                    b"policy_published" => {
                        policy_published = Some(PolicyPublished::parse(&mut reader, &mut buf, bounds)?);
                    },
                    b"record" => {
                        if records.len() >= bounds.max_records {
                            return Err(ReportError::Limits("records"));
                        }
                        if bounds.deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                            return Err(ReportError::Timeout);
                        }
                        records.push(Record::parse(&mut reader, &mut buf, bounds)?);
                    },
                    b"" => (),
                    _ => {
                        reader.skip_tag(&mut buf, bounds)?;
                    }
                );
            } else if name.0.as_bytes() == b"feedback" {
                found_feedback = true;
            } else if !name.0.is_empty() {
                return Err(ReportError::Parse(format!(
                    "Unexpected tag at position {}.",
                    reader.buffer_position()
                )));
            }
        }

        Ok(AggregateReport {
            report_metadata: report_metadata.ok_or_else(|| {
                ReportError::Parse("Missing feedback/report_metadata tag.".into())
            })?,
            policy_published: policy_published.ok_or_else(|| {
                ReportError::Parse("Missing feedback/policy_published tag.".into())
            })?,
            records,
        })
    }
}

impl ReportMetadata {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut rm = ReportMetadata::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"org_name" => {
                    rm.org_name = reader.next_value::<String>(buf, bounds)?.unwrap_or_default();
                },
                b"email" => {
                    rm.email = reader.next_value::<String>(buf, bounds)?.unwrap_or_default();
                },
                b"extra_contact_info" => {
                    rm.extra_contact_info = reader.next_value::<String>(buf, bounds)?;
                },
                b"report_id" => {
                    rm.report_id = reader.next_value::<String>(buf, bounds)?.unwrap_or_default();
                },
                b"date_range" => {
                    rm.date_range = DateRange::parse(reader, buf, bounds)?;
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(rm)
    }
}

impl DateRange {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut dr = DateRange::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"begin" => {
                    dr.begin = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"end" => {
                    dr.end = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(dr)
    }
}

impl PolicyPublished {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut p = PolicyPublished::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"domain" => {
                    p.domain = reader.next_value::<String>(buf, bounds)?.unwrap_or_default();
                },
                b"adkim" => {
                    p.adkim = reader.next_value::<String>(buf, bounds)?.and_then(|v| parse_alignment(&v));
                },
                b"aspf" => {
                    p.aspf = reader.next_value::<String>(buf, bounds)?.and_then(|v| parse_alignment(&v));
                },
                b"p" => {
                    p.p = reader.next_value::<String>(buf, bounds)?.map_or(Policy::Unspecified, |v| parse_policy(&v));
                },
                b"sp" => {
                    p.sp = reader.next_value::<String>(buf, bounds)?.map_or(Policy::Unspecified, |v| parse_policy(&v));
                },
                b"pct" => {
                    p.pct = reader.next_value::<u8>(buf, bounds)?.filter(|pct| *pct <= 100);
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(p)
    }
}

impl Record {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut r = Record::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"row" => {
                    r.row = Row::parse(reader, buf, bounds)?;
                },
                b"identifiers" => {
                    r.identifiers = Identifiers::parse(reader, buf, bounds)?;
                },
                b"auth_results" => {
                    r.auth_results = AuthResults::parse(reader, buf, bounds)?;
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(r)
    }
}

impl Row {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut r = Row::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"source_ip" => {
                    if let Some(ip) = reader.next_value::<IpAddr>(buf, bounds)? {
                        r.source_ip = Some(ip);
                    }
                },
                b"count" => {
                    r.count = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"policy_evaluated" => {
                    r.policy_evaluated = PolicyEvaluated::parse(reader, buf, bounds)?;
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(r)
    }
}

impl PolicyEvaluated {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut pe = PolicyEvaluated::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"disposition" => {
                    pe.disposition = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"dkim" => {
                    pe.dkim = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"spf" => {
                    pe.spf = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"reason" => {
                    pe.reason.push(PolicyOverrideReason::parse(reader, buf, bounds)?);
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(pe)
    }
}

impl PolicyOverrideReason {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut por = PolicyOverrideReason::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"type" => {
                    por.kind = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"comment" => {
                    por.comment = reader.next_value(buf, bounds)?;
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(por)
    }
}

impl Identifiers {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut i = Identifiers::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"envelope_to" => {
                    i.envelope_to = reader.next_value(buf, bounds)?;
                },
                b"envelope_from" => {
                    i.envelope_from = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"header_from" => {
                    i.header_from = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(i)
    }
}

impl AuthResults {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut ar = AuthResults::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"dkim" => {
                    ar.dkim.push(DkimAuthResult::parse(reader, buf, bounds)?);
                },
                b"spf" => {
                    ar.spf.push(SpfAuthResult::parse(reader, buf, bounds)?);
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(ar)
    }
}

impl DkimAuthResult {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut dar = DkimAuthResult::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"domain" => {
                    dar.domain = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"selector" => {
                    dar.selector = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"result" => {
                    dar.result = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"human_result" => {
                    dar.human_result = reader.next_value(buf, bounds)?;
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(dar)
    }
}

impl SpfAuthResult {
    fn parse<R: BufRead>(
        reader: &mut Reader<R>,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Self, ReportError> {
        let mut sar = SpfAuthResult::default();

        while let Some(tag) = reader.next_tag(buf)? {
            let name = tag.name();
            hashify::fnc_map!(name.0.as_bytes(),
                b"domain" => {
                    sar.domain = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"scope" => {
                    sar.scope = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"result" => {
                    sar.result = reader.next_value(buf, bounds)?.unwrap_or_default();
                },
                b"human_result" => {
                    sar.human_result = reader.next_value(buf, bounds)?;
                },
                b"" => (),
                _ => {
                    reader.skip_tag(buf, bounds)?;
                }
            );
        }

        Ok(sar)
    }
}

impl FromStr for PolicyOverride {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "trusted_forwarder" => PolicyOverride::TrustedForwarder,
            "mailing_list" => PolicyOverride::MailingList,
            "local_policy" => PolicyOverride::LocalPolicy,
            "policy_test_mode" => PolicyOverride::PolicyTestMode,
            _ => PolicyOverride::Other,
        })
    }
}

impl FromStr for DmarcStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "pass" => DmarcStatus::Pass,
            "fail" => DmarcStatus::Fail,
            _ => DmarcStatus::Unspecified,
        })
    }
}

impl FromStr for DkimStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "pass" => DkimStatus::Pass,
            "fail" => DkimStatus::Fail,
            "policy" => DkimStatus::Policy,
            "neutral" => DkimStatus::Neutral,
            "temperror" => DkimStatus::TempError,
            "permerror" => DkimStatus::PermError,
            _ => DkimStatus::None,
        })
    }
}

impl FromStr for SpfStatus {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "pass" => SpfStatus::Pass,
            "fail" => SpfStatus::Fail,
            "softfail" => SpfStatus::SoftFail,
            "neutral" => SpfStatus::Neutral,
            "temperror" => SpfStatus::TempError,
            "permerror" => SpfStatus::PermError,
            _ => SpfStatus::None,
        })
    }
}

impl FromStr for SpfScope {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "helo" => SpfScope::Helo,
            "mfrom" => SpfScope::MailFrom,
            _ => SpfScope::Unspecified,
        })
    }
}

impl FromStr for Disposition {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "none" => Disposition::None,
            "pass" => Disposition::Pass,
            "quarantine" => Disposition::Quarantine,
            "reject" => Disposition::Reject,
            _ => Disposition::Unspecified,
        })
    }
}

fn parse_policy(value: &str) -> Policy {
    match value {
        "none" => Policy::None,
        "quarantine" => Policy::Quarantine,
        "reject" => Policy::Reject,
        _ => Policy::Unspecified,
    }
}

fn parse_alignment(value: &str) -> Option<Alignment> {
    match value.as_bytes().first() {
        Some(b'r') => Some(Alignment::Relaxed),
        Some(b's') => Some(Alignment::Strict),
        _ => None,
    }
}

fn xml_error(position: u64) -> ReportError {
    ReportError::Parse(format!("Malformed XML at position {position}."))
}

trait ReaderHelper {
    fn next_tag<'x>(&mut self, buf: &'x mut Vec<u8>)
        -> Result<Option<BytesStart<'x>>, ReportError>;
    fn next_value<T: FromStr>(
        &mut self,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Option<T>, ReportError>;
    fn skip_tag(&mut self, buf: &mut Vec<u8>, bounds: &Bounds) -> Result<(), ReportError>;
}

impl<R: BufRead> ReaderHelper for Reader<R> {
    fn next_tag<'x>(
        &mut self,
        buf: &'x mut Vec<u8>,
    ) -> Result<Option<BytesStart<'x>>, ReportError> {
        buf.clear();
        match self.read_event_into(buf) {
            Ok(Event::Start(e)) => Ok(Some(e)),
            Ok(Event::End(_)) => Ok(None),
            // Fin du document avant la fermeture de l'élément lu : rapport tronqué, refusé
            // (sinon un rapport partiel serait enregistré et clos sous sa clé d'idempotence).
            Ok(Event::Eof) | Err(_) => Err(xml_error(self.buffer_position())),
            _ => Ok(Some(BytesStart::new(""))),
        }
    }

    fn next_value<T: FromStr>(
        &mut self,
        buf: &mut Vec<u8>,
        bounds: &Bounds,
    ) -> Result<Option<T>, ReportError> {
        let mut value: Option<String> = None;

        loop {
            buf.clear();
            let piece: Option<Cow<'_, str>> = match self.read_event_into(buf) {
                Ok(Event::Text(e)) => Some(Cow::Owned(
                    e.xml_content(XmlVersion::Implicit1_0).into_owned(),
                )),
                Ok(Event::CData(e)) => Some(Cow::Owned((*e).to_owned())),
                Ok(Event::GeneralRef(e)) => {
                    let known = match &*e {
                        "lt" => Some("<"),
                        "gt" => Some(">"),
                        "amp" => Some("&"),
                        "apos" => Some("'"),
                        "quot" => Some("\""),
                        _ => None,
                    };
                    Some(match known {
                        Some(text) => Cow::Borrowed(text),
                        None => match e.resolve_char_ref() {
                            Ok(Some(character)) => Cow::Owned(character.to_string()),
                            _ => Cow::Owned(e.xml_content(XmlVersion::Implicit1_0).into_owned()),
                        },
                    })
                }
                Ok(Event::End(_)) => break,
                Ok(Event::Start(_)) | Ok(Event::Eof) => {
                    return Err(xml_error(self.buffer_position()));
                }
                Err(_) => return Err(xml_error(self.buffer_position())),
                _ => None,
            };
            if let Some(piece) = piece {
                let current = value.get_or_insert_with(String::new);
                if current.len().saturating_add(piece.len()) > bounds.max_text {
                    return Err(ReportError::Limits("text"));
                }
                current.push_str(&piece);
            }
        }

        Ok(value.and_then(|v| T::from_str(v.trim()).ok()))
    }

    fn skip_tag(&mut self, buf: &mut Vec<u8>, bounds: &Bounds) -> Result<(), ReportError> {
        let mut tag_count = 0usize;
        loop {
            buf.clear();
            match self.read_event_into(buf) {
                Ok(Event::End(_)) => {
                    if tag_count == 0 {
                        break;
                    }
                    tag_count -= 1;
                }
                Ok(Event::Start(_)) => {
                    tag_count += 1;
                    if tag_count > bounds.max_depth {
                        return Err(ReportError::Limits("depth"));
                    }
                }
                Ok(Event::Eof) | Err(_) => {
                    return Err(xml_error(self.buffer_position()));
                }
                _ => (),
            }
        }
        Ok(())
    }
}
