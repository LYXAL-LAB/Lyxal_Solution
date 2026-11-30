//! Essais réels sur le compte Scaleway du CTO, jamais lancés par défaut (`#[ignore]`). Ils
//! lisent tout dans l'environnement du processus, aucune clé n'est écrite dans le code :
//! `LYXAL_INFRA_LIVE_SECRET_KEY` (clé secrète d'une application IAM limitée au projet d'essai),
//! `LYXAL_INFRA_LIVE_PROJECT_ID`, `LYXAL_INFRA_LIVE_ZONE` (zone d'essai). Une variable absente :
//! l'essai s'arrête aussitôt, sans échec. À lancer depuis une machine qui joint l'API et le DNS
//! sans mandataire (Instance Scaleway : `tests/live/run_on_instance.sh`) :
//! `cargo test -p lyxal_infra --all-features --test it live_scaleway -- --ignored --nocapture --test-threads=1`.

use lyxal_crypto::SecretBytes;
use lyxal_infra::models::{
    AccountCreateParams, ChangeAction, ObservedRecord, PassOutcome, RecordMode, RecordType,
    RecordsReleaseParams, ScalewaySettings, SentChange, ZoneAttachParams, ZoneMode,
    ZoneUpdateParams,
};
use lyxal_infra::provider::Endpoints;
use lyxal_infra::provider::{DnsProvider, ProviderAccount, ProviderRegistry, ZoneRef};
use lyxal_infra::verify::{DnsSettings, HickoryProbe, Verifier};
use lyxal_infra::{InfraMetrics, InfraStore, PassReport, Reconciler};
use lyxal_outbound::HttpSettings;
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::{RecordId, ToSql};
use std::sync::Arc;
use std::time::Duration;
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use crate::reconcile::record;
use crate::support::{bench, put_secret, run, vault};

/// Variables de l'essai réel.
struct LiveEnv {
    secret: String,
    project: String,
    zone: String,
}

fn live_env() -> Option<LiveEnv> {
    match (
        std::env::var("LYXAL_INFRA_LIVE_SECRET_KEY"),
        std::env::var("LYXAL_INFRA_LIVE_PROJECT_ID"),
        std::env::var("LYXAL_INFRA_LIVE_ZONE"),
    ) {
        (Ok(secret), Ok(project), Ok(zone))
            if !secret.is_empty() && !project.is_empty() && !zone.is_empty() =>
        {
            Some(LiveEnv {
                secret,
                project,
                zone,
            })
        }
        _ => {
            eprintln!(
                "essai réel ignoré : LYXAL_INFRA_LIVE_SECRET_KEY, _PROJECT_ID et _ZONE requis"
            );
            None
        }
    }
}

/// Clé du coffre-fort (valeur JSON), jamais affichée.
fn credentials_json(secret: &str) -> String {
    serde_json::json!({ "secret_key": secret }).to_string()
}

fn settings(project: &str) -> ScalewaySettings {
    ScalewaySettings {
        project_id: Some(project.parse().expect("UUID du projet")),
        ..ScalewaySettings::default()
    }
}

/// Adaptateur DNS construit directement (hors passe) : lectures et nettoyage de l'essai.
fn direct_provider(
    registry: &ProviderRegistry,
    env: &LiveEnv,
    cancellation: &CancellationToken,
) -> Arc<dyn DnsProvider> {
    let settings = settings(&env.project);
    registry
        .build(
            ProviderAccount {
                account: "infra_account:essai_direct",
                provider: "scaleway",
                settings: &settings,
                requests_per_second: 2,
                cancellation,
            },
            SecretBytes::new(credentials_json(&env.secret).into_bytes()).expect("clé"),
        )
        .expect("adaptateur")
}

#[tokio::test]
#[ignore = "essai réel : demande un compte Scaleway (variables LYXAL_INFRA_LIVE_*)"]
async fn live_scaleway_read_only() {
    let Some(env) = live_env() else {
        return;
    };
    let registry = ProviderRegistry::new(
        Endpoints::production().expect("adresses"),
        HttpSettings::default(),
        InfraMetrics::new(),
    )
    .expect("client");
    let token = CancellationToken::new();
    let provider = direct_provider(&registry, &env, &token);
    let probe = provider.probe().await.expect("essai du compte");
    assert!(
        probe.zones.iter().any(|z| z.name == env.zone),
        "zone absente du projet"
    );
    let zone_ref = ZoneRef { name: env.zone };
    let remote = provider.zone(&zone_ref).await.expect("zone");
    let records = provider.records(&zone_ref).await.expect("enregistrements");
    eprintln!(
        "zone {:?}, {} serveurs de noms, {} lignes",
        remote.status,
        remote.nameservers.len(),
        records.len()
    );
}

/// Durée maximale de l'attente de la publication sur les serveurs faisant autorité.
const PUBLISH_WAIT: Duration = Duration::from_secs(600);
/// Intervalle entre deux vérifications.
const PUBLISH_POLL: Duration = Duration::from_secs(15);

/// Tout ce que le scénario emporte dans sa tâche.
struct Scenario {
    client: Surreal<Any>,
    store: InfraStore,
    reconciler: Reconciler,
    direct: Arc<dyn DnsProvider>,
    zone_name: String,
    zone_key: String,
    label: String,
}

impl Scenario {
    fn zone_ref(&self) -> ZoneRef {
        ZoneRef {
            name: self.zone_name.clone(),
        }
    }

    fn fqdn(&self, suffix: &str) -> String {
        format!("{}-{suffix}.{}", self.label, self.zone_name)
    }

    async fn pass(&self) -> PassReport {
        self.reconciler
            .reconcile_zone(&self.zone_key, &CancellationToken::new())
            .await
            .expect("passe")
    }

    /// Lignes de la zone lues chez Scaleway, triées (photo comparable).
    async fn rows(&self) -> Vec<ObservedRecord> {
        let mut rows = self
            .direct
            .records(&self.zone_ref())
            .await
            .expect("lecture de la zone");
        rows.sort_by(|a, b| a.provider_id.cmp(&b.provider_id));
        rows
    }

    /// Lignes de l'essai (nom commençant par l'étiquette de l'essai).
    async fn mine(&self) -> Vec<ObservedRecord> {
        self.rows()
            .await
            .into_iter()
            .filter(|r| r.fqdn.starts_with(&self.label))
            .collect()
    }

    async fn declare(&self, subject: &str, records: Vec<lyxal_infra::models::DeclaredRecord>) {
        self.store
            .records_declare(lyxal_infra::models::RecordsDeclareParams {
                owner: "manual".into(),
                subject: subject.into(),
                tenant: None,
                records,
                language: None,
            })
            .await
            .expect("déclaration");
    }

    async fn release(&self, subject: &str) {
        self.store
            .records_release(RecordsReleaseParams {
                owner: "manual".into(),
                subject: subject.into(),
                keep_at_provider: false,
                language: None,
            })
            .await
            .expect("retrait");
    }

    async fn state(&self, subject: &str, fqdn: &str, kind: &str) -> Option<String> {
        let mut response = self
            .client
            .query("SELECT VALUE state FROM ONLY fn::infra__record_key('manual', $subject, $fqdn, $kind)")
            .bind(("subject", subject.to_string()))
            .bind(("fqdn", fqdn.to_string()))
            .bind(("kind", kind.to_string()))
            .await
            .expect("état");
        response.take(0).expect("état lu")
    }
}

/// Changement envoyé directement à l'adaptateur (hors passe) : ligne humaine et nettoyage.
fn direct_change(action: ChangeAction, row: &ObservedRecord, comment: &str) -> SentChange {
    SentChange {
        change: RecordId::new("infra_change", "essai"),
        action,
        record: RecordId::new("infra_record", "essai"),
        provider_id: (action != ChangeAction::Add).then(|| row.provider_id.clone()),
        fqdn: row.fqdn.clone(),
        r#type: row.r#type.clone(),
        value: row.value.clone(),
        ttl: row.ttl,
        comment: comment.into(),
    }
}

/// Supprime chez Scaleway toutes les lignes dont le nom commence par `label` (jamais les autres)
/// et rend le nombre de celles qui restent.
async fn cleanup(direct: &Arc<dyn DnsProvider>, zone: &str, label: &str) -> usize {
    let zone_ref = ZoneRef { name: zone.into() };
    let read = |direct: Arc<dyn DnsProvider>, zone_ref: ZoneRef| async move {
        direct.records(&zone_ref).await.map(|rows| {
            rows.into_iter()
                .filter(|r| r.fqdn.starts_with(label) && r.fqdn != zone)
                .collect::<Vec<_>>()
        })
    };
    let rows = match read(direct.clone(), zone_ref.clone()).await {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("nettoyage : lecture de la zone en échec ({error})");
            return usize::MAX;
        }
    };
    if !rows.is_empty() {
        let deletes: Vec<SentChange> = rows
            .iter()
            .map(|r| direct_change(ChangeAction::Delete, r, ""))
            .collect();
        if let Err(error) = direct.apply(&zone_ref, &deletes).await {
            eprintln!("nettoyage : suppression groupée en échec ({error}), une par une");
            for delete in &deletes {
                if let Err(error) = direct.apply(&zone_ref, std::slice::from_ref(delete)).await {
                    eprintln!("nettoyage : {} {} : {error}", delete.r#type, delete.fqdn);
                }
            }
        }
    }
    match read(direct.clone(), zone_ref).await {
        Ok(left) => {
            eprintln!(
                "nettoyage : {} ligne(s) de l'essai supprimée(s), {} restante(s)",
                rows.len(),
                left.len()
            );
            left.len()
        }
        Err(error) => {
            eprintln!("nettoyage : relecture en échec ({error})");
            usize::MAX
        }
    }
}

/// Cycle complet sur la zone d'essai, par le code réel : coffre-fort, `ProviderRegistry` en
/// production, `Reconciler`, vérification sur les serveurs faisant autorité par
/// `HickoryProbe`. Toutes les lignes écrites portent un nom qui commence par une étiquette tirée
/// au sort (`essai-<8 hex>`) ; elles sont supprimées à la fin, même après un échec. Aucune autre
/// ligne de la zone n'est touchée.
#[tokio::test]
#[ignore = "essai réel : demande un compte Scaleway (variables LYXAL_INFRA_LIVE_*)"]
async fn live_scaleway_full_cycle() {
    let Some(env) = live_env() else {
        return;
    };
    let label = format!("essai-{:08x}", fastrand::u32(..));
    eprintln!("essai {label} sur la zone {}", env.zone);

    let bench = bench().await;
    let vault = vault(&bench.client);
    put_secret(
        &bench.client,
        &vault,
        "infra/scaleway",
        &credentials_json(&env.secret),
    )
    .await;
    let metrics = InfraMetrics::new();
    let registry = ProviderRegistry::new(
        Endpoints::production().expect("adresses"),
        HttpSettings::default(),
        metrics.clone(),
    )
    .expect("client");
    let token = CancellationToken::new();
    let direct = direct_provider(&registry, &env, &token);
    let probe = Arc::new(HickoryProbe::new(&DnsSettings::default()).expect("résolveur"));
    let reconciler = Reconciler::new(
        bench.store.clone(),
        Some(vault),
        registry,
        Verifier::new(probe),
        metrics.clone(),
    );
    bench
        .store
        .account_create(AccountCreateParams {
            key: "essai".into(),
            name: "Scaleway (essai réel)".into(),
            provider: None,
            credentials_path: "infra/scaleway".into(),
            settings: settings(&env.project),
            language: None,
        })
        .await
        .expect("compte");
    let tested = reconciler
        .test_accounts(10, &CancellationToken::new())
        .await
        .expect("essai du compte");
    assert_eq!((tested.tested, tested.ok), (1, 1), "essai du compte");
    let zone_key = bench
        .store
        .zone_attach(ZoneAttachParams {
            account: "infra_account:essai".into(),
            name: env.zone.clone(),
            mode: None,
            tenants: Vec::new(),
            language: None,
        })
        .await
        .expect("zone rattachée")
        .id
        .to_sql();

    let scenario = Scenario {
        client: bench.client.clone(),
        store: bench.store.clone(),
        reconciler,
        direct: direct.clone(),
        zone_name: env.zone.clone(),
        zone_key,
        label: label.clone(),
    };
    // Scénario dans sa propre tâche : un échec d'assertion y est capturé, le nettoyage passe
    // toujours avant de le rendre
    let outcome = tokio::spawn(full_cycle(scenario)).await;
    let left = cleanup(&direct, &env.zone, &label).await;
    if let Err(error) = outcome {
        match error.try_into_panic() {
            Ok(panic) => std::panic::resume_unwind(panic),
            Err(error) => panic!("scénario interrompu : {error}"),
        }
    }
    assert_eq!(left, 0, "lignes de l'essai restées dans la zone");
    let snapshot = metrics.snapshot();
    eprintln!(
        "essai {label} réussi : passes observées {}, appliquées {}, sans changement {}, ajouts {}",
        snapshot.passes_observed,
        snapshot.passes_applied,
        snapshot.passes_noop,
        snapshot.changes_add
    );
}

async fn full_cycle(s: Scenario) {
    let a = s.fqdn("a");
    let short = s.fqdn("txt");
    let long = s.fqdn("long");
    let address = format!("192.0.2.{}", fastrand::u8(1..=254));
    let short_value = format!("lyxal-essai={}", s.label);
    let long_value = format!("v=essai1; p={}", "A0b1C2d3".repeat(40));
    assert!(long_value.len() > 255);

    // 1. Zone en observation : plan calculé, rien n'est écrit chez Scaleway
    assert!(
        s.mine().await.is_empty(),
        "étiquette déjà présente dans la zone"
    );
    s.declare(
        "site",
        vec![
            record(&a, RecordType::A, &[&address], RecordMode::Exclusive),
            record(&short, RecordType::Txt, &[&short_value], RecordMode::Shared),
            record(&long, RecordType::Txt, &[&long_value], RecordMode::Shared),
        ],
    )
    .await;
    let observed = s.pass().await;
    eprintln!(
        "[1/5] observation : {} lignes lues, {} changements prévus, issue {:?}",
        observed.observed, observed.planned, observed.outcome
    );
    assert_eq!(
        observed.outcome,
        Some(PassOutcome::Observed),
        "{observed:?}"
    );
    assert_eq!(observed.planned, 3, "{observed:?}");
    assert_eq!(observed.requests, 0, "{observed:?}");
    // Lignes de l'étiquette relues chez Scaleway : aucune (d'autres essais peuvent écrire dans
    // la zone en même temps, seules celles de cette étiquette sont comparées)
    assert!(s.mine().await.is_empty(), "écriture en observation");

    // 2. Zone gérée : trois ajouts en une requête, marque lyxal:, puis passe sans écriture
    s.store
        .zone_update(ZoneUpdateParams {
            zone: s.zone_key.clone(),
            mode: Some(ZoneMode::Managed),
            ..ZoneUpdateParams::default()
        })
        .await
        .expect("zone gérée");
    let applied = s.pass().await;
    eprintln!(
        "[2/5] passe gérée : {} écrits, {} refusés, {} requête(s), issue {:?}",
        applied.done, applied.failed, applied.requests, applied.outcome
    );
    assert_eq!(applied.outcome, Some(PassOutcome::Applied), "{applied:?}");
    assert_eq!(
        (applied.done, applied.failed, applied.requests),
        (3, 0, 1),
        "{applied:?}"
    );
    let mine = s.mine().await;
    assert_eq!(mine.len(), 3, "{mine:?}");
    assert!(
        mine.iter().all(|r| r
            .comment
            .as_deref()
            .is_some_and(|c| c.starts_with("lyxal:"))),
        "marque lyxal: absente : {mine:?}"
    );
    let found = |fqdn: &str, kind: &str| {
        mine.iter()
            .find(|r| r.fqdn == fqdn && r.r#type == kind)
            .map(|r| r.value.clone())
    };
    assert_eq!(found(&a, "A").as_deref(), Some(address.as_str()));
    assert_eq!(found(&short, "TXT").as_deref(), Some(short_value.as_str()));
    // TXT de plus de 255 octets : Scaleway le range en une chaîne, relu égal
    assert_eq!(found(&long, "TXT").as_deref(), Some(long_value.as_str()));
    for (fqdn, kind) in [(&a, "A"), (&short, "TXT"), (&long, "TXT")] {
        assert_eq!(
            s.state("site", fqdn, kind).await.as_deref(),
            Some("written"),
            "{fqdn} {kind}"
        );
    }
    let again = s.pass().await;
    eprintln!(
        "[2/5] seconde passe : issue {:?}, {} requête(s)",
        again.outcome, again.requests
    );
    assert_eq!(again.outcome, Some(PassOutcome::Noop), "{again:?}");
    assert_eq!(again.requests, 0, "{again:?}");

    // 3. Publication vue par tous les serveurs faisant autorité (attente bornée)
    let started = tokio::time::Instant::now();
    loop {
        run(
            &s.client,
            "UPDATE infra_record SET next_verify_at = time::now() - 1s WHERE state = 'written'",
        )
        .await;
        let report = s
            .reconciler
            .verify_due(10, &CancellationToken::new())
            .await
            .expect("vérification");
        let mut published = 0;
        for (fqdn, kind) in [(&a, "A"), (&short, "TXT"), (&long, "TXT")] {
            if s.state("site", fqdn, kind).await.as_deref() == Some("published") {
                published += 1;
            }
        }
        eprintln!(
            "[3/5] vérification après {} s : {} vérifiés, {} publiés en tout sur 3, {} serveur(s) muet(s)",
            started.elapsed().as_secs(),
            report.checked,
            published,
            report.unavailable
        );
        if published == 3 {
            break;
        }
        assert!(
            started.elapsed() < PUBLISH_WAIT,
            "publication non vue après {} s",
            PUBLISH_WAIT.as_secs()
        );
        tokio::time::sleep(PUBLISH_POLL).await;
    }

    // 4. Ligne humaine (sans marque) puis déclaration contraire : conflit, humain intact
    let human_fqdn = s.fqdn("humain");
    let human_value = "192.0.2.250";
    let human_row = ObservedRecord {
        provider_id: String::new(),
        fqdn: human_fqdn.clone(),
        r#type: "A".into(),
        value: human_value.into(),
        ttl: 3600,
        comment: None,
    };
    let human = match s
        .direct
        .apply(
            &s.zone_ref(),
            &[direct_change(ChangeAction::Add, &human_row, "")],
        )
        .await
    {
        Ok(_) => s
            .mine()
            .await
            .into_iter()
            .find(|r| r.fqdn == human_fqdn && r.comment.is_none()),
        Err(error) => {
            eprintln!("[4/5] ligne humaine refusée par Scaleway ({error}) : étape sautée");
            None
        }
    };
    match &human {
        None => eprintln!("[4/5] ligne humaine sans marque introuvable : étape sautée"),
        Some(human) => {
            s.declare(
                "humain",
                vec![record(
                    &human_fqdn,
                    RecordType::A,
                    &["192.0.2.251"],
                    RecordMode::Exclusive,
                )],
            )
            .await;
            let conflict = s.pass().await;
            eprintln!(
                "[4/5] déclaration contraire à une ligne humaine : {} conflit(s), {} requête(s)",
                conflict.conflicts, conflict.requests
            );
            assert_eq!(conflict.conflicts, 1, "{conflict:?}");
            assert_eq!(conflict.requests, 0, "{conflict:?}");
            assert_eq!(
                s.state("humain", &human_fqdn, "A").await.as_deref(),
                Some("conflict")
            );
            let at_name: Vec<_> = s
                .mine()
                .await
                .into_iter()
                .filter(|r| r.fqdn == human_fqdn)
                .collect();
            assert_eq!(at_name.len(), 1, "{at_name:?}");
            assert_eq!(at_name[0].provider_id, human.provider_id);
            assert_eq!(at_name[0].value, human_value);
            assert_eq!(at_name[0].comment, None);
        }
    }

    // 5. Retrait : la passe supprime les lignes de Lyxal, la ligne humaine reste
    s.release("site").await;
    if human.is_some() {
        s.release("humain").await;
    }
    let released = s.pass().await;
    eprintln!(
        "[5/5] retrait : {} supprimés, {} refusés, {} requête(s), issue {:?}",
        released.done, released.failed, released.requests, released.outcome
    );
    assert_eq!(released.outcome, Some(PassOutcome::Applied), "{released:?}");
    assert_eq!((released.done, released.failed), (3, 0), "{released:?}");
    let left = s.mine().await;
    assert!(
        left.iter().all(|r| r.comment.is_none()),
        "lignes de Lyxal restées : {left:?}"
    );
    if let Some(human) = &human {
        assert!(
            left.iter()
                .any(|r| r.provider_id == human.provider_id && r.value == human_value),
            "ligne humaine supprimée : {left:?}"
        );
    }
    for (fqdn, kind) in [(&a, "A"), (&short, "TXT"), (&long, "TXT")] {
        assert_eq!(
            s.state("site", fqdn, kind).await.as_deref(),
            Some("released"),
            "{fqdn} {kind}"
        );
    }
    let last = s.pass().await;
    assert_eq!(last.outcome, Some(PassOutcome::Noop), "{last:?}");
}
