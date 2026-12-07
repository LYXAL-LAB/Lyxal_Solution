// SPDX-License-Identifier: AGPL-3.0-only

//! [`StaticResolver`] : résolveur des essais (table de réponses, pannes et délais simulés).
//! Sur le modèle du `MockResolver` de Mox (`dns/mock.go`, MIT : tables de réponses par type et
//! pannes par type et nom). Ajouts de Lyxal : un nom présent dans une table pour un autre type
//! répond « aucun enregistrement », un nom absent de toutes les tables « n'existe pas » ; délais
//! simulés ; compte des requêtes. Lectures validées de DANE (sous-lot 7e) : noms signés
//! ([`StaticResolver::set_secure`]), `CNAME`, enregistrements TLSA et état de la sonde DNSSEC
//! fixés par l'essai.

use super::dnssec::SharedDnssecState;
use super::{normalize_name, Answer, DnsError, DnsResult, MailResolver, MxRecord};
use super::{DnssecState, SecureAnswer, SecureResult, TlsaData};
use async_trait::async_trait;
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Longueur maximale d'une suite de `CNAME` suivie par les lectures validées.
const MAX_CNAME_CHAIN: usize = 8;

/// Type d'enregistrement d'une panne simulée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StaticRecordType {
    /// TXT.
    Txt,
    /// MX.
    Mx,
    /// A.
    A,
    /// AAAA.
    Aaaa,
    /// PTR (nom : l'adresse écrite en texte).
    Ptr,
    /// TLSA (lecture validée).
    Tlsa,
    /// CNAME (lecture validée du premier maillon d'une suite).
    Cname,
}

/// Résolveur à réponses fixées, pour les essais : aucune requête réseau.
#[derive(Debug)]
pub struct StaticResolver {
    txt: HashMap<String, Vec<String>>,
    mx: HashMap<String, Vec<MxRecord>>,
    a: HashMap<String, Vec<Ipv4Addr>>,
    aaaa: HashMap<String, Vec<Ipv6Addr>>,
    ptr: HashMap<IpAddr, Vec<String>>,
    failures: HashSet<(StaticRecordType, String)>,
    delay: Option<Duration>,
    queries: AtomicUsize,
    tlsa: HashMap<String, Vec<TlsaData>>,
    cname: HashMap<String, String>,
    secure: HashSet<String>,
    dnssec: SharedDnssecState,
    /// État rendu par la sonde (`None` : l'état courant).
    probe: Option<DnssecState>,
}

impl Default for StaticResolver {
    fn default() -> Self {
        Self {
            txt: HashMap::new(),
            mx: HashMap::new(),
            a: HashMap::new(),
            aaaa: HashMap::new(),
            ptr: HashMap::new(),
            failures: HashSet::new(),
            delay: None,
            queries: AtomicUsize::new(0),
            tlsa: HashMap::new(),
            cname: HashMap::new(),
            secure: HashSet::new(),
            dnssec: SharedDnssecState::new(DnssecState::Off),
            probe: None,
        }
    }
}

fn key(name: &str) -> String {
    normalize_name(name).unwrap_or_default()
}

impl StaticResolver {
    /// Résolveur vide : tout nom « n'existe pas ».
    pub fn new() -> Self {
        Self::default()
    }

    /// Enregistrements TXT d'un nom (remplace les précédents).
    pub fn set_txt(&mut self, name: &str, records: &[&str]) -> &mut Self {
        self.txt.insert(
            key(name),
            records.iter().map(|record| (*record).to_string()).collect(),
        );
        self
    }

    /// Enregistrements MX d'un nom : `(préférence, échangeur)`.
    pub fn set_mx(&mut self, name: &str, records: &[(u16, &str)]) -> &mut Self {
        self.mx.insert(
            key(name),
            records
                .iter()
                .map(|(preference, exchange)| MxRecord {
                    preference: *preference,
                    exchange: key(exchange),
                })
                .collect(),
        );
        self
    }

    /// Adresses d'un nom (A ou AAAA selon la famille de chaque adresse).
    pub fn set_ips(&mut self, name: &str, ips: &[IpAddr]) -> &mut Self {
        let name = key(name);
        let v4: Vec<Ipv4Addr> = ips
            .iter()
            .filter_map(|ip| match ip {
                IpAddr::V4(v4) => Some(*v4),
                IpAddr::V6(_) => None,
            })
            .collect();
        let v6: Vec<Ipv6Addr> = ips
            .iter()
            .filter_map(|ip| match ip {
                IpAddr::V6(v6) => Some(*v6),
                IpAddr::V4(_) => None,
            })
            .collect();
        if !v4.is_empty() {
            self.a.insert(name.clone(), v4);
        }
        if !v6.is_empty() {
            self.aaaa.insert(name, v6);
        }
        self
    }

    /// Noms inverses d'une adresse.
    pub fn set_ptr(&mut self, ip: IpAddr, names: &[&str]) -> &mut Self {
        self.ptr.insert(
            ip.to_canonical(),
            names.iter().map(|name| key(name)).collect(),
        );
        self
    }

    /// Enregistrements TLSA d'un nom (`_25._tcp.<MX>`).
    pub fn set_tlsa(&mut self, name: &str, records: &[TlsaData]) -> &mut Self {
        self.tlsa.insert(key(name), records.to_vec());
        self
    }

    /// `CNAME` d'un nom vers `target`, suivi par les lectures validées.
    pub fn set_cname(&mut self, name: &str, target: &str) -> &mut Self {
        self.cname.insert(key(name), key(target));
        self
    }

    /// Noms dont les réponses validées portent le bit `AD` (zones signées).
    pub fn set_secure(&mut self, names: &[&str]) -> &mut Self {
        for name in names {
            self.secure.insert(key(name));
        }
        self
    }

    /// État DNSSEC du résolveur ; la sonde rend `probe` (`None` : l'état courant) et le garde.
    pub fn set_dnssec(&mut self, state: DnssecState, probe: Option<DnssecState>) -> &mut Self {
        self.dnssec.set(state);
        self.probe = probe;
        self
    }

    /// Panne simulée (`Temporary`) pour ce type et ce nom (pour `Ptr`, l'adresse en texte).
    pub fn fail(&mut self, record_type: StaticRecordType, name: &str) -> &mut Self {
        self.failures.insert((record_type, key(name)));
        self
    }

    /// Délai ajouté à chaque requête.
    pub fn set_delay(&mut self, delay: Duration) -> &mut Self {
        self.delay = Some(delay);
        self
    }

    /// Nombre de requêtes reçues depuis la création.
    pub fn queries(&self) -> usize {
        self.queries.load(Ordering::Relaxed)
    }

    fn known(&self, name: &str) -> bool {
        self.txt.contains_key(name)
            || self.mx.contains_key(name)
            || self.a.contains_key(name)
            || self.aaaa.contains_key(name)
            || self.tlsa.contains_key(name)
            || self.cname.contains_key(name)
    }

    async fn answer<T: Clone>(
        &self,
        record_type: StaticRecordType,
        name: &str,
        table: &HashMap<String, Vec<T>>,
    ) -> DnsResult<T> {
        self.queries.fetch_add(1, Ordering::Relaxed);
        if let Some(delay) = self.delay {
            tokio::time::sleep(delay).await;
        }
        let name = normalize_name(name).ok_or(DnsError::InvalidName)?;
        if self.failures.contains(&(record_type, name.clone())) {
            return Err(DnsError::Temporary);
        }
        match table.get(&name) {
            Some(records) if !records.is_empty() => Ok(Answer {
                records: records.clone(),
            }),
            _ if self.known(&name) => Err(DnsError::NoRecords),
            _ => Err(DnsError::NotFound),
        }
    }

    /// Lecture validée : réponse du nom (après sa suite de `CNAME`), bit `AD` si tous les noms
    /// de la suite sont signés ; `Temporary` tant que la sonde n'a pas validé.
    async fn secure_answer<T: Clone>(
        &self,
        record_type: StaticRecordType,
        name: &str,
        table: &HashMap<String, Vec<T>>,
    ) -> SecureResult<T> {
        if !self.dnssec.get().ready() {
            return Err(DnsError::Temporary);
        }
        let start = normalize_name(name).ok_or(DnsError::InvalidName)?;
        let mut current = start.clone();
        let mut secure = self.secure.contains(&current);
        for _ in 0..MAX_CNAME_CHAIN {
            match self.cname.get(&current) {
                Some(next) => {
                    current = next.clone();
                    secure &= self.secure.contains(&current);
                }
                None => break,
            }
        }
        let answer = self.answer(record_type, &current, table).await?;
        Ok(SecureAnswer {
            records: answer.records,
            secure,
            target: (current != start).then_some(current),
        })
    }
}

#[async_trait]
impl MailResolver for StaticResolver {
    async fn txt(&self, name: &str) -> DnsResult<String> {
        self.answer(StaticRecordType::Txt, name, &self.txt).await
    }

    async fn mx(&self, name: &str) -> DnsResult<MxRecord> {
        self.answer(StaticRecordType::Mx, name, &self.mx).await
    }

    async fn ipv4(&self, name: &str) -> DnsResult<Ipv4Addr> {
        self.answer(StaticRecordType::A, name, &self.a).await
    }

    async fn ipv6(&self, name: &str) -> DnsResult<Ipv6Addr> {
        self.answer(StaticRecordType::Aaaa, name, &self.aaaa).await
    }

    async fn ptr(&self, ip: IpAddr) -> DnsResult<String> {
        self.queries.fetch_add(1, Ordering::Relaxed);
        if let Some(delay) = self.delay {
            tokio::time::sleep(delay).await;
        }
        let ip = ip.to_canonical();
        if self
            .failures
            .contains(&(StaticRecordType::Ptr, ip.to_string()))
        {
            return Err(DnsError::Temporary);
        }
        match self.ptr.get(&ip) {
            Some(names) if !names.is_empty() => Ok(Answer {
                records: names.clone(),
            }),
            _ => Err(DnsError::NotFound),
        }
    }

    fn dnssec_state(&self) -> DnssecState {
        self.dnssec.get()
    }

    async fn dnssec_probe(&self) -> DnssecState {
        if let Some(state) = self.probe {
            self.dnssec.set(state);
        }
        self.dnssec.get()
    }

    async fn mx_secure(&self, name: &str) -> SecureResult<MxRecord> {
        self.secure_answer(StaticRecordType::Mx, name, &self.mx)
            .await
    }

    async fn addresses_secure(&self, name: &str, ipv6: bool) -> SecureResult<IpAddr> {
        if ipv6 {
            let answer = self
                .secure_answer(StaticRecordType::Aaaa, name, &self.aaaa)
                .await?;
            Ok(SecureAnswer {
                records: answer.records.into_iter().map(IpAddr::V6).collect(),
                secure: answer.secure,
                target: answer.target,
            })
        } else {
            let answer = self
                .secure_answer(StaticRecordType::A, name, &self.a)
                .await?;
            Ok(SecureAnswer {
                records: answer.records.into_iter().map(IpAddr::V4).collect(),
                secure: answer.secure,
                target: answer.target,
            })
        }
    }

    async fn tlsa(&self, name: &str) -> SecureResult<TlsaData> {
        self.secure_answer(StaticRecordType::Tlsa, name, &self.tlsa)
            .await
    }

    async fn cname_secure(&self, name: &str) -> SecureResult<String> {
        if !self.dnssec.get().ready() {
            return Err(DnsError::Temporary);
        }
        let table: HashMap<String, Vec<String>> = self
            .cname
            .iter()
            .map(|(owner, target)| (owner.clone(), vec![target.clone()]))
            .collect();
        let answer = self.answer(StaticRecordType::Cname, name, &table).await?;
        Ok(SecureAnswer {
            records: answer.records,
            secure: self.secure.contains(&key(name)),
            target: None,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn absence_et_panne() {
        let mut resolver = StaticResolver::new();
        resolver
            .set_txt("Example.com.", &["v=spf1 -all"])
            .set_ips("example.com", &["192.0.2.1".parse().unwrap()])
            .fail(StaticRecordType::Txt, "panne.example");
        assert_eq!(
            resolver.txt("example.com").await.unwrap().records,
            vec!["v=spf1 -all".to_string()]
        );
        assert_eq!(resolver.mx("example.com").await, Err(DnsError::NoRecords));
        assert_eq!(resolver.ipv6("example.com").await, Err(DnsError::NoRecords));
        assert_eq!(
            resolver.txt("absent.example").await,
            Err(DnsError::NotFound)
        );
        assert_eq!(
            resolver.txt("panne.example").await,
            Err(DnsError::Temporary)
        );
        assert_eq!(
            resolver
                .ips_like("example.com", "10.0.0.1".parse().unwrap())
                .await
                .unwrap()
                .records,
            vec!["192.0.2.1".parse::<IpAddr>().unwrap()]
        );
        assert_eq!(resolver.queries(), 6);
    }

    #[tokio::test]
    async fn lectures_validees() {
        let tlsa = TlsaData {
            usage: 3,
            selector: 1,
            matching: 1,
            data: vec![0xab; 32],
        };
        let mut resolver = StaticResolver::new();
        resolver
            .set_mx("signe.test", &[(10, "mx.signe.test")])
            .set_cname("mx.signe.test", "hote.signe.test")
            .set_ips("hote.signe.test", &["192.0.2.1".parse().unwrap()])
            .set_tlsa("_25._tcp.hote.signe.test", std::slice::from_ref(&tlsa))
            .set_secure(&["signe.test", "mx.signe.test", "hote.signe.test"])
            .fail(StaticRecordType::Tlsa, "_25._tcp.panne.test");
        assert_eq!(
            resolver.mx_secure("signe.test").await,
            Err(DnsError::Temporary),
            "aucune lecture validée avant la sonde"
        );
        resolver.set_dnssec(DnssecState::Unknown, Some(DnssecState::Validating));
        assert_eq!(resolver.dnssec_probe().await, DnssecState::Validating);
        assert!(resolver.mx_secure("signe.test").await.unwrap().secure);
        let ips = resolver
            .addresses_secure("mx.signe.test", false)
            .await
            .unwrap();
        assert!(ips.secure);
        assert_eq!(ips.target.as_deref(), Some("hote.signe.test"));
        assert_eq!(
            resolver
                .addresses_secure("mx.signe.test", true)
                .await
                .unwrap_err(),
            DnsError::NoRecords
        );
        let found = resolver.tlsa("_25._tcp.hote.signe.test").await.unwrap();
        assert_eq!(found.records, vec![tlsa.clone()]);
        assert_eq!(
            found.records[0].presentation(),
            format!("3 1 1 {}", "ab".repeat(32))
        );
        assert!(format!("{tlsa:?}").contains("data_len: 32"));
        assert_eq!(
            resolver.tlsa("_25._tcp.panne.test").await,
            Err(DnsError::Temporary)
        );
        assert_eq!(
            resolver.tlsa("_25._tcp.absent.test").await,
            Err(DnsError::NotFound)
        );
    }
}
