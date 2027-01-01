//! Routes de description du serveur et de ses mesures. `/live`, `/ready` et `/health` sont
//! celles de `lyxal_host::http::health_routes`.

use crate::context::AppContext;
use axum::{extract::State, Json};
use lyxal_connect::ConnectMetricsSnapshot;
use lyxal_host::metrics::MetricsSnapshot;
use lyxal_host::persons::PersonSessionsSnapshot;
use lyxal_infra::InfraMetricsSnapshot;
use serde::Serialize;

#[derive(Serialize)]
pub struct RootResponse {
    name: String,
    version: String,
    environment: String,
    instance_id: String,
}

pub async fn root(State(context): State<AppContext>) -> Json<RootResponse> {
    Json(RootResponse {
        name: context.config.application.name.clone(),
        version: context.config.application.version.clone(),
        environment: context.config.application.environment.clone(),
        instance_id: context.config.application.instance_id.clone(),
    })
}

/// Document `/metrics` : mesures HTTP de l'hôte et, s'ils sont hébergés, du pilotage de
/// l'hébergeur (`infra`, sans nom ni adresse) et des connecteurs (`connect` : appels par
/// connecteur, service, opération, version et issue, durées, renouvellements, webhooks, passes
/// d'interrogation, cumul des compteurs ; sans organisation, connexion ni personne).
#[derive(Serialize)]
pub struct ServerMetrics {
    #[serde(flatten)]
    host: MetricsSnapshot,
    /// Sessions des personnes sur les connexions à la base, et leur plafond.
    person_sessions: PersonSessionsSnapshot,
    #[serde(skip_serializing_if = "Option::is_none")]
    infra: Option<InfraMetricsSnapshot>,
    #[serde(skip_serializing_if = "Option::is_none")]
    connect: Option<ConnectMetricsSnapshot>,
}

pub async fn metrics(State(context): State<AppContext>) -> Json<ServerMetrics> {
    Json(ServerMetrics {
        host: context.metrics.snapshot(),
        person_sessions: context.database.persons().snapshot(),
        infra: context.infra.as_ref().map(|infra| infra.metrics.snapshot()),
        connect: context
            .connect
            .as_ref()
            .map(|connect| connect.metrics.snapshot()),
    })
}
