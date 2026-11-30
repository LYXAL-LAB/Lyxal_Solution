//! Résolution des noms d'hôte et adresses interdites (contrôle SSRF des régimes
//! [`Destination::Declared`](crate::Destination::Declared) et
//! [`Destination::UserChosen`](crate::Destination::UserChosen), et du relais SMTP de
//! `lyxal_notification`).

use async_trait::async_trait;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

/// Résolution d'un nom d'hôte.
#[async_trait]
pub trait HostResolver: Send + Sync {
    /// Adresses de `host` pour le port `port`.
    async fn lookup(&self, host: &str, port: u16) -> std::io::Result<Vec<SocketAddr>>;
}

/// Résolution du système (production).
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemResolver;

#[async_trait]
impl HostResolver for SystemResolver {
    async fn lookup(&self, host: &str, port: u16) -> std::io::Result<Vec<SocketAddr>> {
        Ok(tokio::net::lookup_host((host, port)).await?.collect())
    }
}

/// Table de résolution des essais : nom → adresses (avec le port du faux service).
#[derive(Debug, Clone, Default)]
pub struct StaticResolver {
    entries: HashMap<String, Vec<SocketAddr>>,
}

impl StaticResolver {
    /// Table vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// `host` se résout en `address`.
    pub fn with(mut self, host: &str, address: SocketAddr) -> Self {
        self.entries
            .entry(host.to_ascii_lowercase())
            .or_default()
            .push(address);
        self
    }
}

#[async_trait]
impl HostResolver for StaticResolver {
    async fn lookup(&self, host: &str, _port: u16) -> std::io::Result<Vec<SocketAddr>> {
        self.entries
            .get(&host.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "nom inconnu"))
    }
}

/// Adresse interdite : non publique (boucle locale, privée, lien local, partagée, multidiffusion,
/// diffusion, réservée, documentation), ou adresse IPv4 interdite portée par IPv6.
pub fn forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => forbidden_v4(v4),
        IpAddr::V6(v6) => forbidden_v6(v6),
    }
}

fn forbidden_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    ip.is_unspecified()
        || a == 0 // « ce réseau » 0.0.0.0/8
        || ip.is_loopback() // 127/8
        || ip.is_private() // 10/8, 172.16/12, 192.168/16
        || ip.is_link_local() // 169.254/16 (métadonnées des plateformes)
        || (a == 100 && (64..=127).contains(&b)) // partagée 100.64/10
        || ip.is_multicast() // 224/4
        || ip.is_broadcast()
        || a >= 240 // réservée 240/4
        || (a == 192 && b == 0 && c == 0) // affectations IETF 192.0.0/24
        || (a == 192 && b == 0 && c == 2) // documentation 192.0.2/24
        || (a == 198 && b == 51 && c == 100) // documentation 198.51.100/24
        || (a == 203 && b == 0 && c == 113) // documentation 203.0.113/24
        || (a == 198 && (b == 18 || b == 19)) // essais de performance 198.18/15
        || (a == 192 && b == 88 && c == 99) // relais 6to4 192.88.99/24
}

fn forbidden_v6(ip: Ipv6Addr) -> bool {
    let segments = ip.segments();
    // Adresse IPv4 portée par IPv6 : mappée (::ffff:a.b.c.d), compatible (::a.b.c.d), NAT64
    // (64:ff9b::/96), 6to4 (2002::/16) : jugée comme l'adresse IPv4
    if let Some(v4) = ip.to_ipv4_mapped() {
        return forbidden_v4(v4);
    }
    if segments[..6] == [0, 0, 0, 0, 0, 0] && !ip.is_unspecified() && !ip.is_loopback() {
        return forbidden_v4(Ipv4Addr::from(
            (u32::from(segments[6]) << 16) | u32::from(segments[7]),
        ));
    }
    if segments[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        return forbidden_v4(Ipv4Addr::from(
            (u32::from(segments[6]) << 16) | u32::from(segments[7]),
        ));
    }
    if segments[0] == 0x2002 {
        return forbidden_v4(Ipv4Addr::from(
            (u32::from(segments[1]) << 16) | u32::from(segments[2]),
        ));
    }
    ip.is_unspecified() // ::
        || ip.is_loopback() // ::1
        || ip.is_multicast() // ff00::/8
        || (segments[0] & 0xfe00) == 0xfc00 // locale unique fc00::/7
        || (segments[0] & 0xffc0) == 0xfe80 // lien local fe80::/10
        || (segments[0] & 0xffc0) == 0xfec0 // site local (obsolète) fec0::/10
        || (segments[0] == 0x2001 && segments[1] == 0x0db8) // documentation 2001:db8::/32
        || (segments[0] == 0x2001 && segments[1] == 0) // Teredo 2001::/32
        || segments[..4] == [0x0100, 0, 0, 0] // rejet 100::/64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().expect("adresse")
    }

    #[test]
    fn non_public_addresses_are_forbidden() {
        for refused in [
            "0.0.0.0",
            "0.1.2.3",
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "100.127.255.254",
            "224.0.0.1",
            "255.255.255.255",
            "240.0.0.1",
            "192.0.0.8",
            "192.0.2.10",
            "198.51.100.7",
            "203.0.113.9",
            "198.18.0.1",
            "192.88.99.1",
            "::",
            "::1",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "fec0::1",
            "ff02::1",
            "2001:db8::1",
            "::ffff:10.0.0.1",
            "::ffff:127.0.0.1",
            "::ffff:169.254.169.254",
            "::10.0.0.1",
            "64:ff9b::a00:1",
            "2002:a00:1::1",
            "2001::1",
            "100::1",
        ] {
            assert!(forbidden_ip(ip(refused)), "{refused}");
        }
        for accepted in [
            "8.8.8.8",
            "1.1.1.1",
            "100.63.255.255",
            "100.128.0.1",
            "172.32.0.1",
            "2606:4700:4700::1111",
            "2a00:1450:4007:80e::200e",
            "::ffff:8.8.8.8",
            "64:ff9b::808:808",
        ] {
            assert!(!forbidden_ip(ip(accepted)), "{accepted}");
        }
    }

    #[tokio::test]
    async fn the_static_table_resolves_names_without_case() {
        let table =
            StaticResolver::new().with("Hooks.Exemple.FR", "8.8.8.8:443".parse().expect("a"));
        assert_eq!(
            table.lookup("hooks.exemple.fr", 443).await.expect("nom"),
            vec!["8.8.8.8:443".parse::<SocketAddr>().expect("a")]
        );
        assert!(table.lookup("inconnu.exemple.fr", 443).await.is_err());
    }
}
