// SPDX-License-Identifier: AGPL-3.0-only

//! Sous-lot 7d de bout en bout (plan du lot 7, §8, §15.2) : un transfert d'alias part scellé
//! (ARC, RFC 8617) par la clé RSA du domaine de l'alias, la chaîne se vérifie ; le message
//! scellé, reçu de nouveau au port 25 depuis une adresse que SPF refuse, échoue à DMARC
//! (`p=reject`) : refusé sans scelleur de confiance (dérogation fermée par défaut, Q12), accepté
//! quand le domaine de l'alias est un scelleur de confiance (`arc=pass` noté, dérogation comptée,
//! raison `local_policy` au rapport DMARC). Réception et envoi par deux nœuds de noms différents
//! (`authserv-id` commun de l'installation) : un `Authentication-Results` reçu qui porte notre
//! `authserv-id` ou le nom d'un nœud n'est jamais recopié dans l'`ARC-Authentication-Results`.
//! Réception par la session SMTP du port 25 sur une vraie socket, envoi par le worker vers le
//! faux MX du module `outbound`. Aucun service réel.

use lyxal_mail::auth::{ArcResult, ArcVerifier, MessageHeaders};
use lyxal_mail::dns::{MailResolver, StaticResolver};
use lyxal_mail::models::{AddressCreateParams, RecipientState};
use lyxal_mail::ReportLedger;
use lyxal_surreal::{ToSql, Value};
use std::sync::Arc;

use crate::outbound::{outbound, resolver, run, FakeMx, MxScript, Outbound};
use crate::smtp::{messages_in, serve, stored, Client, Options, HOSTNAME};

/// Nom du worker d'envoi des essais (`tests/it/outbound.rs`), autre nœud que la réception.
const WORKER_HOSTNAME: &str = "mx.lyxal.test";

/// Résultats falsifiés par l'expéditeur : sous l'`authserv-id` de l'installation (retiré à la
/// réception) et sous le nom du nœud qui scelle (gardé, mais pas le nôtre).
const FORGED: &str =
    "Authentication-Results: lyxal.test; dmarc=pass header.from=victime.test;\r\n\tarc=pass\r\n\
Authentication-Results: mx.lyxal.test; dmarc=pass header.from=victime.test; arc=pass\r\n";

const MESSAGE: &str = "From: <x@ailleurs.test>\r\nTo: <equipe@alpha.test>\r\nSubject: Devis\r\n\
Date: Tue, 3 Nov 2026 10:00:00 +0100\r\nMessage-ID: <devis-arc@ailleurs.test>\r\n\r\nBonjour.\r\n";

/// Alias `equipe@alpha.test` remis à jean et transféré vers `externe@ailleurs.test`.
async fn forwarding_alias(out: &Outbound) -> crate::support::Person {
    let jean = out.bench.person("jean", "alpha", &out.domain).await;
    out.bench
        .system
        .address_create(AddressCreateParams {
            domain: out.domain.clone(),
            local_part: "equipe".to_string(),
            kind: "alias".to_string(),
            account: None,
            targets: Some(vec![jean.account.clone()]),
            senders: None,
            forward_to: Some(vec!["externe@ailleurs.test".to_string()]),
        })
        .await
        .expect("alias");
    jean
}

/// Reçoit `FORGED` puis `MESSAGE` au port 25 pour l'alias, sur un nœud autre que celui du
/// worker, et rend le message transféré au faux MX.
async fn forwarded(out: &Outbound) -> String {
    let options = Options::new();
    assert_ne!(options.config.hostname, WORKER_HOSTNAME);
    let server = serve(&out.bench, options).await;
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client
        .transaction(
            "x@ailleurs.test",
            &["equipe@alpha.test"],
            &format!("{FORGED}{MESSAGE}"),
        )
        .await;
    assert!(reply.starts_with("250 "), "{reply}");
    let forwards: Vec<Value> = out
        .bench
        .values("SELECT VALUE id FROM mail_submission WHERE origin = 'forward';")
        .await;
    assert_eq!(forwards.len(), 1);
    let mx = FakeMx::start(MxScript::default()).await;
    let routes: Arc<dyn MailResolver> = Arc::new(resolver("mx.ailleurs.test", &["ailleurs.test"]));
    let worker = out.worker(&mx, routes, None);
    let metrics = worker.metrics();
    let running = run(worker);
    let states = out.wait_final(&forwards[0].to_sql()).await;
    running.stop().await;
    assert_eq!(states[0].1, RecipientState::Delivered);
    assert_eq!(metrics.snapshot()["arc_sealed"], 1);
    let (_, _, bytes) = mx.messages().pop().expect("message transféré");
    String::from_utf8(bytes).expect("texte")
}

/// Clés DKIM actives de l'installation publiées dans `resolver`.
async fn publish_keys(out: &Outbound, resolver: &mut StaticResolver) {
    let records: Vec<String> = out
        .bench
        .values(
            "SELECT VALUE string::concat(selector, '._domainkey.', domain.name, '|',
                IF algorithm = 'rsa-sha256' { 'rsa' } ELSE { 'ed25519' }, '|', public_key)
             FROM mail_dkim_key WHERE state = 'active';",
        )
        .await;
    assert!(!records.is_empty());
    for record in records {
        let mut parts = record.split('|');
        let (name, k, p) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
        );
        resolver.set_txt(name, &[&format!("v=DKIM1; k={k}; p={p}")]);
    }
}

/// Réception d'un serveur qui ne voit pas l'adresse 127.0.0.1 permise par SPF : DMARC
/// `p=reject` échoue pour `ailleurs.test` ; clés DKIM de l'installation publiées.
async fn strict_resolver(out: &Outbound) -> StaticResolver {
    let mut resolver = StaticResolver::new();
    publish_keys(out, &mut resolver).await;
    resolver
        .set_txt("ailleurs.test", &["v=spf1 -all"])
        .set_txt(
            "_dmarc.ailleurs.test",
            &["v=DMARC1; p=reject; rua=mailto:dmarc@ailleurs.test"],
        )
        .set_txt("client.ailleurs.test", &["v=spf1 ip4:127.0.0.1 -all"])
        .set_ptr("127.0.0.1".parse().unwrap(), &["client.ailleurs.test"])
        .set_ips("client.ailleurs.test", &["127.0.0.1".parse().unwrap()]);
    resolver
}

#[tokio::test]
async fn a_forward_is_sealed_and_a_trusted_sealer_lifts_dmarc_at_port_25() {
    let out = outbound().await;
    let jean = forwarding_alias(&out).await;
    let keys = out.provision(StaticResolver::new()).await;

    // Transfert scellé : instance 1 (cv=none) par la clé RSA de alpha.test, résultats de notre
    // réception (autre nœud, même authserv-id) recopiés, jamais ceux falsifiés ; chaîne valide
    let text = forwarded(&out).await;
    assert!(
        text.starts_with("ARC-Seal: i=1; a=rsa-sha256; d=alpha.test; s="),
        "{text}"
    );
    assert!(text.contains("\tcv=none;"), "{text}");
    assert!(
        text.contains("ARC-Authentication-Results: i=1; lyxal.test;\r\n\tspf=pass smtp.mailfrom=ailleurs.test;"),
        "{text}"
    );
    assert!(
        text.contains(&format!("by {HOSTNAME} with ESMTP")),
        "{text}"
    );
    assert!(!text.contains("Authentication-Results: lyxal.test; dmarc=pass"));
    assert_eq!(text.matches("victime.test").count(), 1, "{text}");
    assert!(text.contains(
        "\r\nAuthentication-Results: mx.lyxal.test; dmarc=pass header.from=victime.test; arc=pass\r\n"
    ));
    assert!(text.contains("dmarc=pass header.from=ailleurs.test"));
    assert!(text.contains("\tarc=none smtp.remote-ip=127.0.0.1"));
    assert!(text.ends_with(MESSAGE), "message de l'auteur intact");
    let headers = MessageHeaders::parse(text.as_bytes()).unwrap();
    let chain = ArcVerifier::new(&keys).verify_headers(&headers).await;
    assert_eq!(chain.result, ArcResult::Pass);
    assert_eq!(chain.sealer.as_ref().unwrap().domain, "alpha.test");
    assert_eq!(chain.sealer_dmarc_pass, vec!["ailleurs.test".to_string()]);

    // Reçu de nouveau : sans scelleur de confiance, refusé par DMARC
    let mut options = Options::new();
    options.resolver = strict_resolver(&out).await;
    let server = serve(&out.bench, options).await;
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client
        .transaction("x@ailleurs.test", &["jean@alpha.test"], &text)
        .await;
    assert!(reply.starts_with("550 5.7.1"), "{reply}");
    let snapshot = server.handler.snapshot();
    assert_eq!((snapshot["arc.pass"], snapshot["arc_overrides"]), (1, 0));
    let before = messages_in(&out.bench, &jean.inbox).await.len();

    // Domaine de l'alias en scelleur de confiance : dérogation, message accepté
    let saved: bool = out
        .bench
        .value("RETURN fn::mail_settings_set({ arc_trusted_sealers: ['Alpha.test'] }).ok;")
        .await;
    assert!(saved);
    let ledger = ReportLedger::new();
    let mut options = Options::new();
    options.resolver = strict_resolver(&out).await;
    options.ledger = Some(ledger.clone());
    let server = serve(&out.bench, options).await;
    let (mut client, _) = Client::connect(&server).await;
    client.cmd("EHLO client.ailleurs.test").await;
    let reply = client
        .transaction("x@ailleurs.test", &["jean@alpha.test"], &text)
        .await;
    assert!(reply.starts_with("250 "), "{reply}");
    let snapshot = server.handler.snapshot();
    assert_eq!((snapshot["arc.pass"], snapshot["arc_overrides"]), (1, 1));
    let ids = messages_in(&out.bench, &jean.inbox).await;
    assert_eq!(ids.len(), before + 1);
    let received = stored(&out.bench, &jean, ids.last().unwrap()).await;
    assert!(
        received.contains("dmarc=fail header.from=ailleurs.test policy.dmarc=reject;\r\n\tarc=pass (i=1 d=alpha.test) smtp.remote-ip=127.0.0.1"),
        "{received}"
    );

    // Rapport DMARC : disposition none, raison local_policy commentée
    ledger.flush(&out.bench.system).await.expect("lot écrit");
    let reason: Value = out
        .bench
        .value(
            "RETURN (SELECT VALUE key FROM ONLY mail_report_tally WHERE kind = 'dmarc' LIMIT 1);",
        )
        .await;
    let reason = format!("{reason:?}");
    assert!(
        reason.contains("arc=pass as[1].d=alpha.test as[1].s="),
        "{reason}"
    );
    assert!(reason.contains("\"none\""), "{reason}");
    out.bench
        .value::<bool>("RETURN fn::mail_settings_set({ clear: ['arc_trusted_sealers'] }).ok;")
        .await;
}
