//! Le journal ne nomme jamais un service joint par HTTP, quel que soit `log_filter`. Le journal est
//! global au processus : un second processus de cet essai l'écrit, le premier le relit.

use lyxal_crypto::{rustls, tls_client_config, TlsClientOptions, TlsServerVerification};
use lyxal_host::{config::ObservabilityConfig, telemetry};
use lyxal_outbound::{
    Destination, HostRule, HttpSettings, Method, OutboundClient, OutboundRequest, StaticResolver,
};
use std::process::Command;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

const FILTER: &str = "LYXAL_ESSAI_JOURNAL";

#[test]
fn no_setting_writes_the_name_of_a_service() {
    for filter in [
        "debug",
        "trace",
        "info,hyper_util=trace,reqwest=trace,rustls=trace,h2=trace,hyper_rustls=trace",
        "trace,hyper_util::client::legacy::pool=trace,reqwest::connect=trace",
    ] {
        let done = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "calls_a_service", "--ignored", "--nocapture"])
            .env(FILTER, filter)
            .output()
            .unwrap();
        let journal = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success(), "{journal}");
        assert!(journal.contains("appel fini"), "{journal}");
        assert!(!journal.contains("service-nomme"), "{filter} :\n{journal}");
    }
}

#[tokio::test]
#[ignore = "second processus de l'essai précédent"]
async fn calls_a_service() {
    let Ok(log_filter) = std::env::var(FILTER) else {
        return;
    };
    telemetry::init(&ObservabilityConfig {
        log_filter,
        json_logs: false,
        include_target: true,
        include_thread_ids: false,
    })
    .unwrap();

    let service = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = service.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut stream, _) = service.accept().await.unwrap();
        let mut request = [0; 4096];
        let _ = stream.read(&mut request).await.unwrap();
        let answer = b"HTTP/1.1 204 No Content\r\n\r\n";
        stream.write_all(answer).await.unwrap();
    });
    let resolver = StaticResolver::new().with("service-nomme.exemple.fr", address);
    let client =
        OutboundClient::for_local_tests("lyxal-essai", HttpSettings::default(), resolver).unwrap();
    let destination = Destination::UserChosen {
        url: "https://service-nomme.exemple.fr/chemin",
        hosts: HostRule::AnyPublic,
        allowed_hosts: &[],
    };
    let request = OutboundRequest::new("essai", Method::POST, destination);
    assert_eq!(client.send(request).await.unwrap().status, 204);

    // Poignée de main TLS : `rustls` nomme le serveur
    let config = tls_client_config(&TlsClientOptions {
        verification: TlsServerVerification::WebPki,
        ..TlsClientOptions::default()
    })
    .unwrap();
    let name = "service-nomme.exemple.fr".try_into().unwrap();
    rustls::ClientConnection::new(config, name).unwrap();
    tracing::info!("appel fini");
}
