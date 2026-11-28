//! Routes de description du serveur et de ses mesures. `/live`, `/ready` et `/health` sont
//! celles de `lyxal_host::http::health_routes`.

use crate::context::AppContext;
use axum::{extract::State, Json};
use lyxal_host::metrics::MetricsSnapshot;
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

/// Document `/metrics` : mesures HTTP de l'hôte et, s'il est hébergé, du pilotage de
/// l'hébergeur (`infra`, sans nom ni adresse).
#[derive(Serialize)]
pub struct ServerMetrics {
    #[serde(flatten)]
    host: MetricsSnapshot,
    #[serde(skip_serializing_if = "Option::is_none")]
    infra: Option<InfraMetricsSnapshot>,
}

pub async fn metrics(State(context): State<AppContext>) -> Json<ServerMetrics> {
    Json(ServerMetrics {
        host: context.metrics.snapshot(),
        infra: context.infra.as_ref().map(|infra| infra.metrics.snapshot()),
    })
}
