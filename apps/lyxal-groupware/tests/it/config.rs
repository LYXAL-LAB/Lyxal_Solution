//! Configuration : fichiers livrés, variables `LYXAL_GROUPWARE__*`, et chaque refus de la
//! validation (`README.md` de l'hôte, §3).

use crate::support::{smtp_listener, toml, try_config};
use lyxal_groupware::config::{GroupwareConfig, LogClientIp};
use lyxal_mail::net::{MailProtocol, TlsMode};
use std::fs;
use std::path::Path;
use std::time::Duration;

fn refused(extra: &str) -> String {
    match try_config(&toml("config", extra)) {
        Ok(_) => panic!("configuration acceptée : {extra}"),
        Err(error) => {
            assert_eq!(error.code(), "GROUPWARE_CONFIGURATION_INVALID", "{error}");
            error.to_string()
        }
    }
}

/// Charge les fichiers livrés `default.toml` et `<environment>.toml` (copié en
/// `development.toml`, l'environnement lu par défaut).
fn shipped(environment: &str) -> GroupwareConfig {
    let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("config");
    let directory = tempfile::tempdir().expect("tempdir");
    fs::copy(
        shipped.join("default.toml"),
        directory.path().join("default.toml"),
    )
    .expect("default.toml");
    fs::copy(
        shipped.join(format!("{environment}.toml")),
        directory.path().join("development.toml"),
    )
    .expect("fichier d'environnement");
    GroupwareConfig::load_with_environment(directory.path(), Some(Default::default()))
        .expect("configuration livrée valide")
}

#[test]
fn shipped_files_are_valid() {
    let development = shipped("development");
    assert_eq!(development.http.bind.to_string(), "127.0.0.1:8090");
    assert_eq!(development.listeners.len(), 8);
    assert_eq!(development.listeners[0].protocol, MailProtocol::Smtp);
    assert_eq!(development.listeners[0].tls, TlsMode::StartTls);
    assert!(development.tls.default.is_some());
    for listener in &development.listeners {
        assert!(listener
            .bind
            .iter()
            .all(|address| address.ip().is_loopback()));
        assert_ne!(listener.tls, TlsMode::None, "{}", listener.id);
    }
    assert_eq!(development.limits.connections_per_network, [30, 90, 270]);
    assert_eq!(development.limits.connections_per_minute, [300, 900, 2700]);
    assert_eq!(development.limits.memory_budget_bytes, 512 * 1024 * 1024);

    let production = shipped("production");
    assert!(
        production.listeners.is_empty(),
        "aucune écoute en production"
    );
    assert!(production.observability.json_logs);
    assert_eq!(production.observability.log_client_ip, LogClientIp::Network);
}

#[test]
fn defaults_apply_without_limits_section() {
    let config = try_config(&toml("config", "")).expect("configuration");
    assert!(config.listeners.is_empty());
    assert_eq!(config.limits.max_connections, 4096);
    assert_eq!(config.limits.drain_seconds, 30);
    assert_eq!(config.limits.connection_base_bytes, 64 * 1024);
    assert_eq!(config.limits.max_tracked_networks, 100_000);
    assert_eq!(config.observability.log_client_ip, LogClientIp::Network);
}

#[test]
fn environment_variables_use_the_groupware_prefix() {
    let directory = tempfile::tempdir().expect("tempdir");
    fs::write(
        directory.path().join("default.toml"),
        toml("config", "[limits]\ndrain_seconds = 5\n"),
    )
    .unwrap();
    let variables = [
        ("LYXAL_GROUPWARE__HTTP__BIND", "127.0.0.1:9191"),
        ("LYXAL_GROUPWARE__LIMITS__CONNECTIONS_PER_NETWORK", "3,6,9"),
        (
            "LYXAL_GROUPWARE__LIMITS__DENY_NETWORKS",
            "192.0.2.0/24,2001:db8::/32",
        ),
        ("LYXAL_GROUPWARE__OBSERVABILITY__LOG_CLIENT_IP", "full"),
        // Variable de lyxal-server : sans effet ici
        ("LYXAL__HTTP__BIND", "127.0.0.1:1"),
    ]
    .iter()
    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
    .collect();
    let config = GroupwareConfig::load_with_environment(directory.path(), Some(variables))
        .expect("configuration");
    assert_eq!(config.http.bind.to_string(), "127.0.0.1:9191");
    assert_eq!(config.limits.connections_per_network, [3, 6, 9]);
    assert_eq!(config.limits.deny_networks.len(), 2);
    assert_eq!(config.observability.log_client_ip, LogClientIp::Full);
}

#[test]
fn database_password_is_refused_in_files() {
    let text = toml("config", "").replace(
        "connect_timeout_seconds = 5",
        "connect_timeout_seconds = 5\npassword = \"secret\"",
    );
    let error = try_config(&text).expect_err("mot de passe dans un fichier");
    assert!(
        error
            .to_string()
            .contains("LYXAL_GROUPWARE__DATABASE__PASSWORD seulement"),
        "{error}"
    );
}

#[test]
fn listener_settings_are_checked() {
    let limits = "[limits]\ndrain_seconds = 5\n";
    let cases: &[(&str, &str)] = &[
        // Identifiant
        (
            "\n[[listeners]]\nid = \"SMTP\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:0\"]\ntls = \"none\"\n",
            "invalide",
        ),
        (
            "\n[[listeners]]\nid = \"un_identifiant_beaucoup_trop_long_33\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:0\"]\ntls = \"none\"\n",
            "invalide",
        ),
        (
            &format!("{}{}", smtp_listener("smtp", ""), smtp_listener("smtp", "")),
            "déclaré deux fois",
        ),
        // Adresses
        (
            "\n[[listeners]]\nid = \"smtp\"\nprotocol = \"smtp\"\nbind = []\ntls = \"none\"\n",
            "au moins une adresse",
        ),
        (
            "\n[[listeners]]\nid = \"a\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:2525\"]\ntls = \"none\"\n\n[[listeners]]\nid = \"b\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:2525\"]\ntls = \"none\"\n",
            "liée deux fois",
        ),
        // TLS (G7) : certificat obligatoire, modes par protocole
        (
            "\n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n",
            "aucun certificat déclaré",
        ),
        (
            "\n[[listeners]]\nid = \"submission\"\nprotocol = \"submission\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n",
            "aucun certificat déclaré",
        ),
        (
            "\n[[listeners]]\nid = \"smtps\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n",
            "TLS implicite non défini",
        ),
        (
            "\n[[listeners]]\nid = \"sieve\"\nprotocol = \"managesieve\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\n",
            "TLS implicite non défini",
        ),
        (
            &smtp_listener("smtp", "tls_min_version = \"1.3\""),
            "sans effet sur une écoute en clair",
        ),
        (
            &smtp_listener("smtp", "tls_min_version = \"1.1\""),
            "variant constructor 1.1",
        ),
        (
            &smtp_listener("smtp", "proxy_networks = [\"proxy.local\"]"),
            "proxy.local",
        ),
        (
            "\n[[listeners]]\nid = \"imap\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"none\"\n",
            "sans TLS refusé",
        ),
        (
            &smtp_listener("smtp", "max_connections = 0"),
            "max_connections",
        ),
        // Valeurs inconnues
        (
            "\n[[listeners]]\nid = \"x\"\nprotocol = \"lmtp\"\nbind = [\"127.0.0.1:0\"]\ntls = \"none\"\n",
            "protocole inconnu",
        ),
        (
            "\n[[listeners]]\nid = \"x\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:0\"]\ntls = \"maybe\"\n",
            "mode TLS inconnu",
        ),
        (
            &smtp_listener("smtp", "proxy_header = true"),
            "unknown field",
        ),
    ];
    for (listeners, expected) in cases {
        let message = refused(&format!("{limits}{listeners}"));
        assert!(message.contains(expected), "{expected} : {message}");
    }
    // Le port HTTP compte comme une adresse liée
    let text =
        toml("config", limits).replace("127.0.0.1:0\"\ngraceful", "127.0.0.1:2525\"\ngraceful");
    let message = match try_config(&format!(
        "{text}\n[[listeners]]\nid = \"smtp\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:2525\"]\ntls = \"none\"\n"
    )) {
        Ok(_) => panic!("adresse du port HTTP reprise par une écoute"),
        Err(error) => error.to_string(),
    };
    assert!(message.contains("liée deux fois"), "{message}");
}

#[test]
fn limits_are_bounded() {
    let cases = [
        ("memory_budget_bytes = 1048576", "memory_budget_bytes"),
        ("connection_base_bytes = 1024", "connection_base_bytes"),
        ("max_connections = 70000", "max_connections"),
        (
            "connections_per_network = [0, 90, 270]",
            "connections_per_network",
        ),
        (
            "connections_per_minute = [300, 900, 2000000]",
            "connections_per_minute",
        ),
        ("max_tracked_networks = 10", "max_tracked_networks"),
        ("deny_networks = [\"pas un réseau\"]", "réseau invalide"),
        ("drain_seconds = 0", "drain_seconds"),
        ("drain_seconds = 45", "module_stop_timeout_seconds"),
        ("inconnu = 1", "unknown field"),
    ];
    for (setting, expected) in cases {
        let extra = if setting.starts_with("drain_seconds") {
            format!("[limits]\n{setting}\n")
        } else {
            format!("[limits]\ndrain_seconds = 5\n{setting}\n")
        };
        let message = refused(&extra);
        assert!(message.contains(expected), "{setting} : {message}");
    }
}

const TLS: &str = "[tls]\ndefault = { certificate = \"/etc/lyxal/tls/mail.pem\", private_key = \"/etc/lyxal/tls/mail.key\" }\n";

#[test]
fn tls_listeners_are_accepted_with_a_certificate() {
    let config = try_config(&toml(
        "config",
        &format!(
            "[limits]\ndrain_seconds = 5\nproxy_header_timeout_seconds = 3\n{TLS}\n[[tls.certificates]]\nnames = [\"mail.example.test\", \"*.example.test\"]\ncertificate = \"/etc/lyxal/tls/mail.pem\"\nprivate_key = \"/etc/lyxal/tls/mail.key\"\n{}{}{}{}",
            "\n[[listeners]]\nid = \"smtp\"\nprotocol = \"smtp\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n",
            "\n[[listeners]]\nid = \"submissions\"\nprotocol = \"submission\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\ntls_min_version = \"1.3\"\n",
            "\n[[listeners]]\nid = \"imaps\"\nprotocol = \"imap\"\nbind = [\"127.0.0.1:0\"]\ntls = \"implicit\"\nproxy_networks = [\"10.0.0.0/8\", \"2001:db8::/32\"]\n",
            "\n[[listeners]]\nid = \"sieve\"\nprotocol = \"managesieve\"\nbind = [\"127.0.0.1:0\"]\ntls = \"starttls\"\n",
        ),
    ))
    .expect("configuration TLS valide");
    assert_eq!(config.listeners.len(), 4);
    assert_eq!(config.listeners[1].tls, TlsMode::Implicit);
    assert_eq!(config.listeners[2].proxy_networks.len(), 2);
    assert_eq!(config.tls.reload_interval_seconds, 60);
    assert_eq!(config.tls.handshake_timeout_seconds, 30);
    assert_eq!(config.tls.certificates[0].names.len(), 2);
    assert_eq!(config.limits.proxy_header_timeout_seconds, 3);
}

#[test]
fn tls_settings_are_checked() {
    let cases = [
        (format!("{TLS}reload_interval_seconds = 1\n"), "reload_interval_seconds"),
        (format!("{TLS}handshake_timeout_seconds = 0\n"), "handshake_timeout_seconds"),
        (
            "[tls]\n[[tls.certificates]]\nnames = []\ncertificate = \"/a.pem\"\nprivate_key = \"/a.key\"\n".to_string(),
            "au moins un nom",
        ),
        (
            "[tls]\n[[tls.certificates]]\nnames = [\"a.example.test\"]\ncertificate = \"/a.pem\"\nprivate_key = \"/a.key\"\n\n[[tls.certificates]]\nnames = [\"A.example.test\"]\ncertificate = \"/b.pem\"\nprivate_key = \"/b.key\"\n".to_string(),
            "déclaré deux fois",
        ),
        (
            "[tls]\ndefault = { certificate = \"\", private_key = \"/a.key\" }\n".to_string(),
            "chemin de certificat ou de clé vide",
        ),
        (format!("{TLS}inconnu = 1\n"), "unknown field"),
        (
            "[limits]\ndrain_seconds = 5\nproxy_header_timeout_seconds = 0\n".to_string(),
            "proxy_header_timeout_seconds",
        ),
    ];
    for (section, expected) in cases {
        let message = refused(&section);
        assert!(message.contains(expected), "{section} : {message}");
    }
}

/// Clés maîtresses du coffre-fort et clé secrète d'un support S3 : jamais dans un fichier ;
/// supports, antivirus, exécuteurs et support du courrier contrôlés (décision M13 du lot 4).
#[test]
fn vault_and_storage_settings_are_checked() {
    for key in ["master_key", "previous_master_key"] {
        let message = refused(&format!(
            "[secrets]\nmaster_key_id = \"vault-1\"\n{key} = \"cle-dans-un-fichier\"\n"
        ));
        assert!(
            message.contains(&format!("LYXAL_GROUPWARE__SECRETS__{}", key.to_uppercase())),
            "{message}"
        );
        assert!(!message.contains("cle-dans-un-fichier"), "{message}");
    }
    let message = refused(
        "[storage.s3.ovh]\nendpoint = \"https://s3.test\"\nregion = \"gra\"\nbucket = \"b\"\naccess_key_id = \"k\"\nsecret_access_key = \"secret-dans-un-fichier\"\n",
    );
    assert!(!message.contains("secret-dans-un-fichier"), "{message}");

    assert!(refused("[storage.antivirus]\ntimeout_seconds = 5\n").contains("storage.antivirus"));
    assert!(refused("[scheduler]\nworkers = 0\n").contains("scheduler.workers"));
    assert!(
        refused("[storage.disk]\nroot = \"/tmp/lyxal\"\n[mail]\nstorage_backend = \"ovh\"\n")
            .contains("mail.storage_backend")
    );
    let config = try_config(&toml("config", "[storage.disk]\nroot = \"/tmp/lyxal\"\n"))
        .expect("support disque");
    assert_eq!(config.mail.storage_backend, "default");
    assert!(config.secrets.master_key.is_none());
}

#[test]
fn dns_publication_values_derive_from_the_smtp_hostname_and_outbound() {
    let values = |extra: &str| {
        try_config(&toml("config", extra))
            .expect("configuration")
            .dns_publish(&[])
    };
    // MX et SPF tirés de smtp.hostname et des adresses sortantes ; DMARC p=none ; ttl 3 600
    let derived =
        values("[outbound]\nsource_ipv4 = \"192.0.2.10\"\nsource_ipv6 = \"2001:db8::10\"\n")
            .expect("valeurs");
    assert_eq!(derived.mx_hosts.len(), 1);
    assert_eq!(
        (
            derived.mx_hosts[0].priority,
            derived.mx_hosts[0].host.as_str()
        ),
        (10, "mx.lyxal.test")
    );
    assert_eq!(
        derived.spf,
        "v=spf1 a:mx.lyxal.test ip4:192.0.2.10 ip6:2001:db8::10 -all"
    );
    assert_eq!(derived.dmarc, "v=DMARC1; p=none");
    assert_eq!(derived.ttl, Some(3600));
    // Relais sortant : jamais d'include: tiré de relay.host (son nom de connexion n'a souvent
    // aucune politique SPF : permerror) ; spf donné explicitement exigé au démarrage
    let relay =
        "[outbound.relay]\nhost = \"relais.exemple.test\"\nport = 587\ntls = \"starttls\"\ncredentials_path = \"mail/relay\"\n";
    let message = refused(relay);
    assert!(message.contains("dns.publish.spf"), "{message}");
    assert!(message.contains("outbound.relay"), "{message}");
    assert!(!message.contains("mail/relay"), "{message}");
    assert!(!message.contains("relais.exemple.test"), "{message}");
    let relayed = values(&format!(
        "{relay}[dns.publish]\nspf = \"v=spf1 include:spf.relais.exemple.test -all\"\n"
    ))
    .expect("valeurs");
    assert_eq!(relayed.spf, "v=spf1 include:spf.relais.exemple.test -all");
    // Relais sans publication DNS : rien à exiger
    assert_eq!(
        values(&format!("{relay}[dns.publish]\nenabled = false\n")),
        None
    );
    // Valeurs données : gardées telles quelles, à la place de celles de smtp.hostname
    let given = values(
        "[dns.publish]\nmx_hosts = [{ priority = 10, host = \"mx1.exemple.test\" }, { priority = 20, host = \"mx2.exemple.test\" }]\nspf = \"v=spf1 a:mx1.exemple.test -all\"\ndmarc = \"v=DMARC1; p=quarantine\"\nttl = 600\n",
    )
    .expect("valeurs");
    assert_eq!(given.mx_hosts.len(), 2);
    assert_eq!(given.spf, "v=spf1 a:mx1.exemple.test -all");
    assert_eq!(given.dmarc, "v=DMARC1; p=quarantine");
    assert_eq!(given.ttl, Some(600));
    // Publication coupée ; clé inconnue refusée
    assert_eq!(values("[dns.publish]\nenabled = false\n"), None);
    assert!(refused("[dns.publish]\ninconnu = 1\n").contains("inconnu"));
}

#[test]
fn the_reports_section_has_defaults_and_bounds() {
    // Rapports reçus (sous-lot 7a) : valeurs par défaut de lyxal_mail_proto::report
    let config = try_config(&toml("config", "")).expect("configuration");
    let limits = config.reports.limits().expect("bornes");
    assert_eq!(limits.max_part_bytes, 10 << 20);
    assert_eq!(limits.max_decompressed_bytes, 50 << 20);
    assert_eq!(limits.max_ratio, 200);
    assert_eq!(limits.max_read_time, Duration::from_secs(10));
    let config = try_config(&toml(
        "config",
        "\n[reports]\nmax_ratio = 50\nread_seconds = 3\n",
    ))
    .expect("configuration");
    let limits = config.reports.limits().expect("bornes");
    assert_eq!(limits.max_ratio, 50);
    assert_eq!(limits.max_read_time, Duration::from_secs(3));
    for (extra, named) in [
        ("max_ratio = 5", "reports.max_ratio"),
        ("max_part_bytes = 1024", "reports.max_part_bytes"),
        (
            "max_decompressed_bytes = 65536",
            "reports.max_decompressed_bytes",
        ),
        ("max_xml_depth = 200", "reports.max_xml_depth"),
        ("read_seconds = 0", "reports.read_seconds"),
    ] {
        let message = refused(&format!("\n[reports]\n{extra}\n"));
        assert!(message.contains(named), "{extra} : {message}");
    }
    assert!(refused("\n[reports]\ninconnu = 1\n").contains("inconnu"));
}

#[test]
fn the_report_identity_is_required_when_reports_are_enabled() {
    // Rapports émis (sous-lot 7c) : organisation, contact et expéditeur exigés et contrôlés
    let config = try_config(&toml("config", "")).expect("configuration");
    assert!(config.reports.identity().expect("identité").is_none());
    let message = refused("\n[reports]\nenabled = true\n");
    assert!(message.contains("reports.organization"), "{message}");
    let valid = "organization = \"Alpha\"\ncontact = \"Postmaster@Alpha.test\"\nfrom = \"noreply@alpha.test\"";
    let config = try_config(&toml(
        "config",
        &format!("\n[reports]\nenabled = true\n{valid}\n"),
    ))
    .expect("configuration");
    let identity = config
        .reports
        .identity()
        .expect("identité")
        .expect("rapports actifs");
    assert_eq!(identity.organization, "Alpha");
    assert_eq!(identity.contact, "postmaster@alpha.test");
    assert_eq!(identity.from, "noreply@alpha.test");
    for (extra, named) in [
        (
            "organization = \"\"\ncontact = \"a@b.test\"\nfrom = \"c@d.test\"",
            "reports.organization",
        ),
        (
            "organization = \"Alpha\"\ncontact = \"sans-arobase\"\nfrom = \"c@d.test\"",
            "reports.contact",
        ),
        (
            "organization = \"Alpha\"\ncontact = \"a@b.test\"\nfrom = \"é@d.test\"",
            "reports.from",
        ),
        (
            "organization = \"Alpha\"\ncontact = \"a@b.test\"",
            "reports.from",
        ),
    ] {
        let message = refused(&format!("\n[reports]\nenabled = true\n{extra}\n"));
        assert!(message.contains(named), "{extra} : {message}");
    }
}

#[test]
fn the_published_dmarc_carries_no_report_address() {
    // L'adresse rua= de chaque domaine est ajoutée par lyxal_mail (sous-lot 7a)
    for dmarc in [
        "v=DMARC1; p=none; rua=mailto:x@exemple.test",
        "v=DMARC1; p=none; RUF = mailto:x@exemple.test",
    ] {
        let message = refused(&format!("\n[dns.publish]\ndmarc = \"{dmarc}\"\n"));
        assert!(message.contains("ni rua= ni ruf="), "{message}");
    }
}

#[test]
fn the_search_section_has_defaults_and_bounds() {
    let config = try_config(&toml("config", "")).expect("configuration");
    assert!(config.search.enabled);
    let settings = config.search.settings().expect("réglages");
    assert_eq!(settings.languages.len(), 2);
    assert_eq!(settings.batch, 32);
    // Pièces jointes (sous-lot 9c) : valeurs de Stalwart, 3 s sous le délai de 5 s
    let attachments = settings.limits.attachments;
    assert_eq!(attachments.max_attachments, 64);
    assert_eq!(attachments.extract.max_input_bytes, 64 << 20);
    assert_eq!(attachments.extract.max_part_bytes, 64 << 20);
    assert_eq!(attachments.extract.max_total_bytes, 256 << 20);
    assert_eq!(attachments.time, Duration::from_secs(3));
    let config = try_config(&toml(
        "config",
        "\n[search]\nlanguages = [\"de\", \"DE\", \"fr\"]\nbatch = 8\nattachment_max_count = 0\nattachment_max_bytes = 2097152\nattachment_max_part_bytes = 1048576\nattachment_max_decompressed_bytes = 4194304\nattachment_seconds = 2\n",
    ))
    .expect("configuration");
    let settings = config.search.settings().expect("réglages");
    assert_eq!(settings.languages.len(), 2);
    assert_eq!(settings.batch, 8);
    let attachments = settings.limits.attachments;
    assert_eq!(attachments.max_attachments, 0);
    assert_eq!(attachments.extract.max_input_bytes, 2 << 20);
    assert_eq!(attachments.extract.max_part_bytes, 1 << 20);
    assert_eq!(attachments.extract.max_total_bytes, 4 << 20);
    assert_eq!(attachments.time, Duration::from_secs(2));
    for (extra, named) in [
        ("languages = []", "search.languages"),
        ("languages = [\"zh\"]", "search.languages"),
        ("batch = 33", "search.batch"),
        ("lease_seconds = 10", "search.lease_seconds"),
        ("idle_seconds = 0", "search.idle_seconds"),
        ("timeout_seconds = 61", "search.timeout_seconds"),
        ("max_text_bytes = 1024", "search.max_text_bytes"),
        ("attachment_max_count = 1001", "search.attachment_max_count"),
        ("attachment_max_bytes = 1024", "search.attachment_max_bytes"),
        (
            "attachment_max_part_bytes = 0",
            "search.attachment_max_part_bytes",
        ),
        (
            "attachment_max_decompressed_bytes = 2147483648",
            "search.attachment_max_decompressed_bytes",
        ),
        ("attachment_seconds = 5", "search.attachment_seconds"),
        ("attachment_seconds = 0", "search.attachment_seconds"),
    ] {
        let message = refused(&format!("\n[search]\n{extra}\n"));
        assert!(message.contains(named), "{extra} : {message}");
    }
}

#[test]
fn dnssec_and_dane_settings_are_checked() {
    use lyxal_mail::dns::DnssecMode;
    // Par défaut : aucune lecture validée, DANE sans effet
    let defaults = try_config(&toml("config", "")).expect("défauts");
    assert_eq!(defaults.dns.dnssec_mode().unwrap(), DnssecMode::Off);
    assert_eq!(defaults.outbound.dane, None);
    // trust_ad : serveurs explicites en boucle locale, ou nommés dans trusted_ad_servers
    let local = try_config(&toml(
        "config",
        "[dns]\nservers = [\"127.0.0.1:5353\", \"::1\"]\ndnssec = \"trust_ad\"\n[outbound]\ndane = true\n",
    ))
    .expect("résolveur local");
    let dns = local.dns.dns_config().expect("réglages DNS");
    assert_eq!(dns.dnssec, DnssecMode::TrustAd);
    let named = try_config(&toml(
        "config",
        "[dns]\nservers = [\"192.0.2.53\"]\ndnssec = \"trust_ad\"\ntrusted_ad_servers = [\"192.0.2.53\"]\n",
    ))
    .expect("serveur nommé");
    assert_eq!(named.dns.dns_config().unwrap().trusted_ad_servers.len(), 1);
    // Refus : mode inconnu, serveur distant non nommé, serveurs du système, dane sans DNSSEC
    assert!(refused("[dns]\ndnssec = \"validate\"\n").contains("dns.dnssec"));
    refused("[dns]\nservers = [\"192.0.2.53\"]\ndnssec = \"trust_ad\"\n");
    refused("[dns]\ndnssec = \"trust_ad\"\n");
    assert!(refused("[outbound]\ndane = true\n").contains("outbound.dane"));
    // dane = false toujours permis
    try_config(&toml("config", "[outbound]\ndane = false\n")).expect("dane coupé");
}
