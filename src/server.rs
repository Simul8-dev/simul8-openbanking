// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Openbanking
// SPDX-License-Identifier: Apache-2.0

//! Axum state and router for Simul8:Openbanking (`simul8/DESIGN.md` §2.1).

use std::collections::HashMap;
use std::sync::Arc;

use axum::routing::{get, post, put};
use uuid::Uuid;

use crate::handlers::AppState;

/// The simulator ids this family owns.
pub const SIMULATORS: &[&str] = &["fdx-provider", "obl-provider"];

/// The schema this family owns.
pub const SCHEMA: &str = "openbanking";

/// Build the service state.
///
/// # Errors
///
/// Returns the error from any boot step the shell surfaces.
pub async fn build_state(core: sentin8::shell::ServiceCore) -> anyhow::Result<AppState> {
    let workload_registry =
        match sentin8::auth::workload_registry::WorkloadMap::boot_load("simul8:openbanking").await
        {
            Ok(map) => map,
            Err(e) => {
                tracing::warn!(error = %e, "simul8-openbanking: workload registry unavailable at boot");
                sentin8::auth::workload_registry::WorkloadMap::boot_load_empty("simul8:openbanking")
            }
        };

    let runtime = simul8::runtime::SimulatorState {
        config: Arc::new(simul8::runtime::SimulatorConfig::new(
            "simul8:openbanking",
            simul8::contracts::SimulatorFamily::Openbanking,
            SIMULATORS,
            SCHEMA,
        )
        .declaring(simul8::contracts::ProviderConfigDeclaration {
            provider_kind: "fdx-provider".to_string(),
            config_keys: vec!["fdx_base_url".to_string(), "provider_id".to_string()],
            target: "openfin8.provider_profiles.fdx_base_url".to_string(),
            description: "A provider profile whose FDX base URL is the simulator".to_string(),
        })
        .declaring(simul8::contracts::ProviderConfigDeclaration {
            provider_kind: "obl-provider".to_string(),
            config_keys: vec!["base_url".to_string()],
            target: "openfin8.obl_provider.base_url".to_string(),
            description: "An OBL provider whose base URL is the simulator".to_string(),
        })),
        pool: core.pool.clone(),
        shell_config: core.config.clone(),
        workload_registry,
        policy: core.admin.policy.clone(),
        admin: core.admin.clone(),
        scenarios: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        opt_ins: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
    };

    let env_id = std::env::var("SIMUL8_OPENBANKING_ENV_ID")
        .ok()
        .and_then(|v| Uuid::parse_str(v.trim()).ok());

    // Load this environment's opt-in at boot (best effort; the
    // enabled rows below remain the gate authority).
    simul8::runtime::boot_load_opt_in(&runtime, env_id).await;

    Ok(AppState { runtime, env_id })
}

/// Add this service's routes onto the shell-provided router.
pub fn routes(router: axum::Router<AppState>) -> axum::Router<AppState> {
    router
        .route("/v1/health", get(crate::handlers::health))
        // DATA-6: the FDX v6 provider surface the recipient journey reads.
        .route("/fdx/v6/accounts", get(crate::fdx::list_accounts))
        .route("/fdx/v6/accounts/{id}", get(crate::fdx::get_account))
        .route(
            "/fdx/v6/accounts/{id}/transactions",
            get(crate::fdx::get_transactions),
        )
        .route(
            "/fdx/v6/accounts/{id}/payment-networks",
            get(crate::fdx::get_payment_networks),
        )
        .route("/fdx/v6/customers", get(crate::fdx::list_customers))
        .route(
            "/fdx/v6/consents/{id}",
            get(crate::fdx::get_consent),
        )
        .route(
            "/fdx/v6/consents/{id}/revocation",
            put(crate::fdx::revoke_consent),
        )
        .route("/fdx/v6/transfers", post(crate::fdx::create_transfer))
        .route("/fdx/v6/capability", get(crate::fdx::capability))
        .route("/fdx/v6/availability", get(crate::fdx::availability))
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
