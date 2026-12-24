// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Mail
// SPDX-License-Identifier: Apache-2.0

//! Axum state and router for Simul8:Mail (`simul8/DESIGN.md` §2.1).

use std::collections::HashMap;
use std::sync::Arc;

use axum::routing::{get, post};

use crate::handlers::AppState;

/// The simulator ids this family owns.
pub const SIMULATORS: &[&str] = &["smtp-relay", "webhook"];

/// The schema this family owns.
pub const SCHEMA: &str = "mail";

/// Build the service state.
///
/// # Errors
///
/// Returns the error from any boot step the shell surfaces.
pub async fn build_state(core: sentin8::shell::ServiceCore) -> anyhow::Result<AppState> {
    let workload_registry =
        match sentin8::auth::workload_registry::WorkloadMap::boot_load("simul8:mail").await {
            Ok(map) => map,
            Err(e) => {
                tracing::warn!(error = %e, "simul8-mail: workload registry unavailable at boot");
                sentin8::auth::workload_registry::WorkloadMap::boot_load_empty("simul8:mail")
            }
        };

    let runtime = simul8::runtime::SimulatorState {
        config: Arc::new(simul8::runtime::SimulatorConfig::new(
            "simul8:mail",
            simul8::contracts::SimulatorFamily::Mail,
            SIMULATORS,
            SCHEMA,
        )
            .declaring(simul8::contracts::ProviderConfigDeclaration {
                provider_kind: "smtp_relay".to_string(),
                config_keys: vec!["gateway_url".to_string(), "bearer_token".to_string()],
                target: "post.gateways.gateway_url".to_string(),
                description: "A post gateway row pointing at the simulator relay".to_string(),
            })),
        pool: core.pool.clone(),
        shell_config: core.config.clone(),
        workload_registry,
        policy: core.admin.policy.clone(),
        admin: core.admin.clone(),
        scenarios: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        opt_ins: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
    };

    let env_id = std::env::var("SIMUL8_MAIL_ENV_ID")
        .ok()
        .and_then(|v| uuid::Uuid::parse_str(v.trim()).ok());
    let webhook_secret = std::env::var("SIMUL8_MAIL_WEBHOOK_SECRET")
        .ok()
        .filter(|s| !s.trim().is_empty());

    simul8::runtime::boot_load_opt_in(&runtime, env_id).await;

    Ok(AppState {
        runtime,
        env_id,
        webhook_secret,
    })
}

/// Add this service's routes onto the shell-provided router.
pub fn routes(router: axum::Router<AppState>) -> axum::Router<AppState> {
    router
        .route("/v1/health", get(crate::handlers::health))
        // The HTTP SMTP relay gateway (post's `smtp_relay` contract).
        .route("/relay", post(crate::relay::smtp_relay))
        // The signed webhook receiver (auth's delivery contract).
        .route("/webhook", post(crate::webhook::receive_webhook))
        // Operator / test helper.
        .route("/v1/relay/test", post(crate::handlers::relay_test))
        .merge(simul8::runtime::management_routes(axum::Router::new()))
        .route(
            "/v1/admin/policy-sets",
            get(sentin8::shield::admin::list_policy_sets::<AppState>),
        )
        .route(
            "/v1/admin/policy-sets/{name}",
            get(sentin8::shield::admin::get_policy_set::<AppState>)
                .put(sentin8::shield::admin::put_policy_set::<AppState>)
                .delete(sentin8::shield::admin::delete_policy_set::<AppState>),
        )
        .route(
            "/v1/admin/policy-sets/{name}/test",
            post(sentin8::shield::admin::test_policy_set::<AppState>),
        )
}
