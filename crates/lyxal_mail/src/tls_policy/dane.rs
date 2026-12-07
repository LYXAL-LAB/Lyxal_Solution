// SPDX-License-Identifier: AGPL-3.0-only

//! DANE pour SMTP à l'envoi (sous-lot 7e ; RFC 7672 §2, plan du lot 7 §9.3).
//!
//! Lectures faites au résolveur local qui valide (décision W2, [`MailResolver::mx_secure`],
//! [`MailResolver::addresses_secure`], [`MailResolver::tlsa`]) :
//!
//! 1. MX du domaine ([`DaneResolver::domain`]) : réponse non signée → aucun DANE pour le domaine
//!    (RFC 7672 §2.2.1) ; panne → échec temporaire de l'envoi (le domaine peut être signé) ;
//!    aucun MX (MX implicite) → décision laissée aux adresses du domaine. Le domaine et sa forme
//!    après `CNAME` sont gardés ([`DaneNextHop`]) comme noms de référence DANE-TA (§3.2.2).
//! 2. Adresses de chaque MX ([`DaneResolver::host`]) : réponse non signée sans `CNAME` → aucun
//!    DANE pour ce MX ; suite de `CNAME` non signée → premier maillon lu seul
//!    ([`MailResolver::cname_secure`]) : signé → TLSA au seul nom du MX, sinon aucun DANE, panne
//!    → MX inutilisable ; panne des adresses → MX inutilisable (RFC 7672 §2.2.2).
//! 3. TLSA `_25._tcp.<nom>` : d'abord au nom final d'une suite de `CNAME` entièrement signée,
//!    puis au nom du MX (RFC 7672 §2.2.2) ; réponse signée → politique du MX ([`DaneHost::Usable`], ou
//!    [`DaneHost::Unusable`] quand aucun enregistrement n'est utilisable) ; absence ou réponse
//!    non signée → aucun DANE ; panne → MX inutilisable (`dnssec-invalid`).
//!
//! Les enregistrements sont contrôlés par `lyxal_crypto::TlsaRecord::from_parts` (usages
//! DANE-TA et DANE-EE seuls, données mal formées écartées) et remis à `lyxal_crypto` pour la
//! vérification du certificat (`TlsServerVerification::Dane`) ; aucune cryptographie ici.

use std::sync::Arc;

use lyxal_crypto::{DaneTlsa, TlsaRecord, DANE_MAX_TLSA_RECORDS};

use crate::dns::{DnsError, MailResolver, TlsaData};
use crate::outbound::IpFamily;

/// Longueur maximale d'une ligne de politique gardée pour les rapports TLS (borne de
/// `mail_report_tally.policy`) ; une ligne plus longue (certificat entier) n'est pas gardée.
pub const MAX_POLICY_LINE: usize = 260;
/// Lignes de politique gardées au plus.
const MAX_POLICY_LINES: usize = 40;

/// Politique DANE d'un MX pour les rapports TLS (RFC 8460 §4.4, `policy-type: tlsa`) : données
/// publiques seulement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DanePolicy {
    /// Identifiant (32 caractères hexadécimaux de l'empreinte BLAKE3 du MX et des lignes) : clé
    /// des comptes d'une même politique.
    pub id: String,
    /// Enregistrements TLSA en forme de présentation (`3 1 1 …`), 40 au plus, lignes de plus de
    /// [`MAX_POLICY_LINE`] caractères omises.
    pub lines: Vec<String>,
}

/// Domaine de l'étape suivante (domaine destinataire) dont les MX sont signés, gardé pendant la
/// lecture des MX : ses noms sont des noms de référence d'un certificat DANE-TA (RFC 7672
/// §3.2.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaneNextHop {
    /// Domaine d'origine (minuscules, sans point final).
    pub domain: String,
    /// Dernier nom de la suite de `CNAME` signée du domaine, s'il diffère.
    pub expanded: Option<String>,
}

/// DANE pour un domaine destinataire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DaneDomain {
    /// MX non signés (ou domaine inexistant) : aucun DANE.
    Insecure,
    /// MX signés, ou aucun MX : la politique de chaque MX décide.
    Secure(DaneNextHop),
    /// Lecture validée des MX en échec : envoi repoussé (échec temporaire).
    Failed,
}

/// DANE pour un MX.
#[derive(Clone, Debug)]
pub enum DaneHost {
    /// Adresses ou TLSA non signés : aucun DANE (MTA-STS ou TLS opportuniste).
    Insecure,
    /// Adresses signées, aucun enregistrement TLSA : aucun DANE.
    NoRecords,
    /// TLSA utilisables : STARTTLS exigé, certificat vérifié par les TLSA, jamais de repli.
    Usable {
        /// Enregistrements et noms de référence remis à `lyxal_crypto`.
        tlsa: Arc<DaneTlsa>,
        /// Politique pour les rapports TLS.
        policy: Arc<DanePolicy>,
    },
    /// TLSA signés mais aucun utilisable : STARTTLS exigé sans authentification du certificat,
    /// jamais de repli en clair ; compté `tlsa-invalid`.
    Unusable {
        /// Politique pour les rapports TLS.
        policy: Arc<DanePolicy>,
    },
    /// Lecture validée des adresses ou des TLSA en échec : MX inutilisable (`dnssec-invalid`).
    Failed,
}

impl DaneHost {
    /// Le MX est protégé par DANE (TLSA signés, utilisables ou non) : STARTTLS exigé, MTA-STS
    /// ignoré pour ce MX (RFC 8461 §2).
    pub fn protected(&self) -> bool {
        matches!(self, Self::Usable { .. } | Self::Unusable { .. })
    }

    /// Politique pour les rapports TLS, si le MX a des TLSA.
    pub fn policy(&self) -> Option<&Arc<DanePolicy>> {
        match self {
            Self::Usable { policy, .. } | Self::Unusable { policy } => Some(policy),
            _ => None,
        }
    }

    /// Nom court (journal, mesures).
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Insecure => "insecure",
            Self::NoRecords => "no_tlsa",
            Self::Usable { .. } => "usable",
            Self::Unusable { .. } => "unusable",
            Self::Failed => "failed",
        }
    }
}

/// Lecture des politiques DANE au résolveur du nœud.
#[derive(Clone)]
pub struct DaneResolver {
    resolver: Arc<dyn MailResolver>,
    families: Vec<bool>,
}

impl std::fmt::Debug for DaneResolver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DaneResolver")
            .field("dnssec", &self.resolver.dnssec_state())
            .finish_non_exhaustive()
    }
}

impl DaneResolver {
    /// Lecteur sur le résolveur du nœud ; adresses lues dans les familles de l'envoi.
    pub fn new(resolver: Arc<dyn MailResolver>, families: &[IpFamily]) -> Self {
        Self {
            resolver,
            families: families
                .iter()
                .map(|family| matches!(family, IpFamily::Ipv6))
                .collect(),
        }
    }

    /// Le résolveur valide (dernière sonde réussie) : DANE peut s'appliquer ; sinon suspendu.
    pub fn ready(&self) -> bool {
        self.resolver.dnssec_state().ready()
    }

    /// DANE pour le domaine destinataire `domain` (forme ASCII).
    pub async fn domain(&self, domain: &str) -> DaneDomain {
        let next_hop = |expanded: Option<String>| {
            let domain = domain.trim_end_matches('.').to_ascii_lowercase();
            DaneDomain::Secure(DaneNextHop {
                expanded: expanded.filter(|expanded| *expanded != domain),
                domain,
            })
        };
        match self.resolver.mx_secure(domain).await {
            Ok(answer) if answer.secure => next_hop(answer.target),
            Ok(_) => DaneDomain::Insecure,
            // MX implicite (RFC 5321 §5.1) : les adresses du domaine décident
            Err(DnsError::NoRecords) => next_hop(None),
            Err(DnsError::NotFound | DnsError::InvalidName) => DaneDomain::Insecure,
            Err(DnsError::Temporary | DnsError::Refused) => DaneDomain::Failed,
        }
    }

    /// DANE pour le MX `name` du domaine `next_hop`, dont les MX sont signés.
    pub async fn host(&self, next_hop: &DaneNextHop, name: &str) -> DaneHost {
        let mut target = None;
        let mut found = false;
        // Suite de `CNAME` des adresses entièrement validée
        let mut expanded_secure = true;
        for ipv6 in &self.families {
            match self.resolver.addresses_secure(name, *ipv6).await {
                Ok(answer) => {
                    if !answer.secure {
                        if answer.target.is_none() {
                            // Adresses non signées, sans alias : aucun DANE
                            return DaneHost::Insecure;
                        }
                        expanded_secure = false;
                    }
                    found = true;
                    if target.is_none() {
                        target = answer.target;
                    }
                }
                Err(error) if error.is_absent() => {}
                Err(_) => return DaneHost::Failed,
            }
        }
        if !found {
            // Adresses lues hors validation mais absentes de la réponse validée
            return DaneHost::Failed;
        }
        let name = name.trim_end_matches('.').to_ascii_lowercase();
        let mut bases = Vec::with_capacity(2);
        if expanded_secure {
            // RFC 7672 §2.2.2 : nom final d'abord, puis nom d'origine
            if let Some(target) = target.filter(|target| *target != name) {
                bases.push(target);
            }
        } else {
            // Suite non signée (zone d'un hébergeur) : DANE reste possible au nom d'origine
            // si son premier `CNAME` est signé (RFC 7672 §2.2.2) ; le nom final n'est jamais
            // cru, ni comme base TLSA ni comme nom de référence
            match self.resolver.cname_secure(&name).await {
                Ok(answer) if answer.secure => {}
                Ok(_) => return DaneHost::Insecure,
                // Alias vu par la lecture des adresses mais absent ici, ou panne : MX écarté
                Err(_) => return DaneHost::Failed,
            }
        }
        bases.push(name.clone());
        for base in &bases {
            match self.resolver.tlsa(&format!("_25._tcp.{base}")).await {
                Ok(answer) if answer.secure => {
                    return host_policy(next_hop, &name, base, &answer.records)
                }
                // TLSA d'une zone non signée : sans effet
                Ok(_) => {}
                Err(error) if error.is_absent() => {}
                Err(_) => return DaneHost::Failed,
            }
        }
        DaneHost::NoRecords
    }
}

/// Politique d'un MX depuis ses TLSA signés trouvés à `base`.
fn host_policy(next_hop: &DaneNextHop, name: &str, base: &str, records: &[TlsaData]) -> DaneHost {
    let lines: Vec<String> = records
        .iter()
        .map(TlsaData::presentation)
        .filter(|line| line.len() <= MAX_POLICY_LINE)
        .take(MAX_POLICY_LINES)
        .collect();
    let id = lyxal_crypto::blake3_hex(format!("tlsa|{name}|{}", lines.join("\n")).as_bytes())[..32]
        .to_string();
    let policy = Arc::new(DanePolicy { id, lines });
    // Usages PKIX et valeurs inconnues (Ok(None)) comme données mal formées (Err) : écartés
    let usable: Vec<TlsaRecord> = records
        .iter()
        .filter_map(|record| {
            TlsaRecord::from_parts(record.usage, record.selector, record.matching, &record.data)
                .ok()
                .flatten()
        })
        .take(DANE_MAX_TLSA_RECORDS)
        .collect();
    if usable.is_empty() {
        return DaneHost::Unusable { policy };
    }
    // Noms de référence d'un DANE-TA (RFC 7672 §3.2.2) : base TLSA, nom du MX, domaine de
    // l'étape suivante et sa forme après `CNAME` (4 au plus, borne de `DaneTlsa`)
    let mut names: Vec<String> = Vec::with_capacity(4);
    for candidate in [
        Some(base),
        Some(name),
        Some(next_hop.domain.as_str()),
        next_hop.expanded.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if !names.iter().any(|known| known == candidate) {
            names.push(candidate.to_string());
        }
    }
    match DaneTlsa::new(usable, names) {
        Ok(tlsa) => DaneHost::Usable {
            tlsa: Arc::new(tlsa),
            policy,
        },
        Err(_) => DaneHost::Unusable { policy },
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::dns::{DnssecState, StaticRecordType, StaticResolver};

    fn ee(byte: u8) -> TlsaData {
        TlsaData {
            usage: 3,
            selector: 1,
            matching: 1,
            data: vec![byte; 32],
        }
    }

    fn resolver() -> StaticResolver {
        let mut resolver = StaticResolver::new();
        resolver
            .set_dnssec(DnssecState::Validating, None)
            .set_mx("signe.test", &[(10, "mx.signe.test")])
            .set_ips("mx.signe.test", &["192.0.2.1".parse().unwrap()])
            .set_tlsa("_25._tcp.mx.signe.test", &[ee(1)])
            .set_secure(&["signe.test", "mx.signe.test", "_25._tcp.mx.signe.test"]);
        resolver
    }

    fn hop(domain: &str) -> DaneNextHop {
        DaneNextHop {
            domain: domain.to_string(),
            expanded: None,
        }
    }

    fn dane(resolver: StaticResolver) -> DaneResolver {
        DaneResolver::new(Arc::new(resolver), &[IpFamily::Ipv4, IpFamily::Ipv6])
    }

    #[tokio::test]
    async fn signed_mx_with_usable_records() {
        let dane = dane(resolver());
        assert!(dane.ready());
        assert_eq!(
            dane.domain("signe.test").await,
            DaneDomain::Secure(hop("signe.test"))
        );
        let host = dane.host(&hop("signe.test"), "mx.signe.test").await;
        let DaneHost::Usable { tlsa, policy } = &host else {
            panic!("politique utilisable attendue : {host:?}");
        };
        assert!(host.protected());
        assert_eq!(tlsa.records().len(), 1);
        assert_eq!(policy.lines, vec![format!("3 1 1 {}", "01".repeat(32))]);
        assert_eq!(policy.id.len(), 32);
    }

    #[tokio::test]
    async fn unsigned_zones_and_absent_records_use_no_dane() {
        let mut unsigned = resolver();
        unsigned.set_mx("clair.test", &[(10, "mx.clair.test")]);
        let dane = dane(unsigned);
        assert_eq!(dane.domain("clair.test").await, DaneDomain::Insecure);
        assert_eq!(dane.domain("absent.test").await, DaneDomain::Insecure);
        // MX implicite : décision par les adresses
        let mut implicit = resolver();
        implicit
            .set_ips("seul.test", &["192.0.2.9".parse().unwrap()])
            .set_secure(&["seul.test"]);
        let dane = self::dane(implicit);
        assert_eq!(
            dane.domain("seul.test").await,
            DaneDomain::Secure(hop("seul.test"))
        );
        assert!(matches!(
            dane.host(&hop("seul.test"), "seul.test").await,
            DaneHost::NoRecords
        ));

        // Adresses non signées : aucun DANE
        let mut half = resolver();
        half.set_ips("mx2.signe.test", &["192.0.2.2".parse().unwrap()])
            .set_tlsa("_25._tcp.mx2.signe.test", &[ee(2)]);
        let dane = self::dane(half);
        assert!(matches!(
            dane.host(&hop("signe.test"), "mx2.signe.test").await,
            DaneHost::Insecure
        ));
    }

    #[tokio::test]
    async fn failures_and_unusable_records_are_told_apart() {
        let mut failing = resolver();
        failing
            .set_ips("mx3.signe.test", &["192.0.2.3".parse().unwrap()])
            .set_secure(&["mx3.signe.test"])
            .fail(StaticRecordType::Tlsa, "_25._tcp.mx3.signe.test")
            .fail(StaticRecordType::Mx, "panne.test");
        let dane = dane(failing);
        assert!(matches!(
            dane.host(&hop("signe.test"), "mx3.signe.test").await,
            DaneHost::Failed
        ));
        assert_eq!(dane.domain("panne.test").await, DaneDomain::Failed);

        // PKIX-EE (1) et SHA-256 de mauvaise longueur : aucun utilisable
        let mut unusable = resolver();
        unusable.set_tlsa(
            "_25._tcp.mx.signe.test",
            &[
                TlsaData { usage: 1, ..ee(4) },
                TlsaData {
                    data: vec![5; 31],
                    ..ee(5)
                },
            ],
        );
        let dane = self::dane(unusable);
        let host = dane.host(&hop("signe.test"), "mx.signe.test").await;
        assert!(matches!(host, DaneHost::Unusable { .. }), "{host:?}");
        assert!(host.protected());
        assert_eq!(host.policy().unwrap().lines.len(), 2);

        // Sonde pas encore faite : suspendu
        let mut waiting = resolver();
        waiting.set_dnssec(DnssecState::Unknown, None);
        assert!(!self::dane(waiting).ready());
    }

    #[tokio::test]
    async fn cname_expanded_name_is_tried_first() {
        let mut chained = resolver();
        chained
            .set_mx("alias.test", &[(10, "mx.alias.test")])
            .set_cname("mx.alias.test", "hote.heberge.test")
            .set_ips("hote.heberge.test", &["192.0.2.7".parse().unwrap()])
            .set_tlsa("_25._tcp.hote.heberge.test", &[ee(7)])
            .set_tlsa("_25._tcp.mx.alias.test", &[ee(8)])
            .set_secure(&[
                "alias.test",
                "mx.alias.test",
                "hote.heberge.test",
                "_25._tcp.hote.heberge.test",
                "_25._tcp.mx.alias.test",
            ]);
        let dane = dane(chained);
        let DaneHost::Usable { tlsa, .. } = dane.host(&hop("alias.test"), "mx.alias.test").await
        else {
            panic!("politique utilisable attendue");
        };
        assert_eq!(tlsa.records()[0].data(), &[7u8; 32]);

        // Rien au nom final : nom du MX
        let mut fallback = resolver();
        fallback
            .set_cname("mx.alias.test", "hote.heberge.test")
            .set_ips("hote.heberge.test", &["192.0.2.7".parse().unwrap()])
            .set_tlsa("_25._tcp.mx.alias.test", &[ee(8)])
            .set_secure(&[
                "mx.alias.test",
                "hote.heberge.test",
                "_25._tcp.mx.alias.test",
            ]);
        let DaneHost::Usable { tlsa, .. } = self::dane(fallback)
            .host(&hop("alias.test"), "mx.alias.test")
            .await
        else {
            panic!("politique utilisable attendue");
        };
        assert_eq!(tlsa.records()[0].data(), &[8u8; 32]);
    }

    #[tokio::test]
    async fn signed_cname_to_unsigned_zone_uses_original_name() {
        // RFC 7672 §2.2.2 : premier CNAME signé, cible non signée → TLSA au nom du MX seul
        let mut hosted = resolver();
        hosted
            .set_mx("alias.test", &[(10, "mx.alias.test")])
            .set_cname("mx.alias.test", "hote.clair.test")
            .set_ips("hote.clair.test", &["192.0.2.7".parse().unwrap()])
            .set_tlsa("_25._tcp.hote.clair.test", &[ee(7)])
            .set_tlsa("_25._tcp.mx.alias.test", &[ee(8)])
            .set_secure(&["alias.test", "mx.alias.test", "_25._tcp.mx.alias.test"]);
        let host = dane(hosted).host(&hop("alias.test"), "mx.alias.test").await;
        let DaneHost::Usable { tlsa, .. } = &host else {
            panic!("politique utilisable attendue : {host:?}");
        };
        assert_eq!(
            tlsa.records()[0].data(),
            &[8u8; 32],
            "jamais le nom final non signé"
        );
        let record = TlsaRecord::from_parts(3, 1, 1, &[8; 32]).unwrap().unwrap();
        assert_eq!(
            **tlsa,
            DaneTlsa::new(vec![record], names(&["mx.alias.test", "alias.test"])).unwrap(),
            "nom final non signé jamais nom de référence"
        );

        // Premier maillon non signé : aucun DANE
        let mut unsigned = resolver();
        unsigned
            .set_cname("mx.alias.test", "hote.clair.test")
            .set_ips("hote.clair.test", &["192.0.2.7".parse().unwrap()])
            .set_tlsa("_25._tcp.mx.alias.test", &[ee(8)])
            .set_secure(&["_25._tcp.mx.alias.test"]);
        assert!(matches!(
            dane(unsigned)
                .host(&hop("alias.test"), "mx.alias.test")
                .await,
            DaneHost::Insecure
        ));

        // Lecture du premier maillon en panne : MX inutilisable
        let mut failing = resolver();
        failing
            .set_cname("mx.alias.test", "hote.clair.test")
            .set_ips("hote.clair.test", &["192.0.2.7".parse().unwrap()])
            .set_secure(&["mx.alias.test"])
            .fail(StaticRecordType::Cname, "mx.alias.test");
        assert!(matches!(
            dane(failing)
                .host(&hop("alias.test"), "mx.alias.test")
                .await,
            DaneHost::Failed
        ));
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_string()).collect()
    }

    #[tokio::test]
    async fn dane_ta_reference_names_include_next_hop_domain() {
        // RFC 7672 §3.2.2 : domaine de l'étape suivante et sa forme après CNAME acceptés
        let ta = TlsaData { usage: 2, ..ee(9) };
        let mut chained = resolver();
        chained
            .set_cname("client.test", "heberge.test")
            .set_mx("heberge.test", &[(10, "mx.heberge.test")])
            .set_cname("mx.heberge.test", "hote.heberge.test")
            .set_ips("hote.heberge.test", &["192.0.2.9".parse().unwrap()])
            .set_tlsa("_25._tcp.hote.heberge.test", std::slice::from_ref(&ta))
            .set_secure(&[
                "client.test",
                "heberge.test",
                "mx.heberge.test",
                "hote.heberge.test",
                "_25._tcp.hote.heberge.test",
            ]);
        let dane = dane(chained);
        let DaneDomain::Secure(next_hop) = dane.domain("Client.Test.").await else {
            panic!("domaine signé attendu");
        };
        assert_eq!(
            next_hop,
            DaneNextHop {
                domain: "client.test".to_string(),
                expanded: Some("heberge.test".to_string()),
            }
        );
        let DaneHost::Usable { tlsa, .. } = dane.host(&next_hop, "mx.heberge.test").await else {
            panic!("politique utilisable attendue");
        };
        let record = TlsaRecord::from_parts(2, 1, 1, &[9; 32]).unwrap().unwrap();
        assert_eq!(
            *tlsa,
            DaneTlsa::new(
                vec![record.clone()],
                names(&[
                    "hote.heberge.test",
                    "mx.heberge.test",
                    "client.test",
                    "heberge.test",
                ]),
            )
            .unwrap()
        );

        // MX implicite : le domaine est le nom du MX, aucun doublon
        let mut implicit = resolver();
        implicit
            .set_ips("seul.test", &["192.0.2.9".parse().unwrap()])
            .set_tlsa("_25._tcp.seul.test", std::slice::from_ref(&ta))
            .set_secure(&["seul.test", "_25._tcp.seul.test"]);
        let dane = self::dane(implicit);
        let DaneDomain::Secure(next_hop) = dane.domain("seul.test").await else {
            panic!("domaine signé attendu");
        };
        let DaneHost::Usable { tlsa, .. } = dane.host(&next_hop, "seul.test").await else {
            panic!("politique utilisable attendue");
        };
        assert_eq!(
            *tlsa,
            DaneTlsa::new(vec![record], names(&["seul.test"])).unwrap()
        );
    }
}
