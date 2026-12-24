// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Openbanking
// SPDX-License-Identifier: Apache-2.0

//! The FDX v6 recipient journey simulator (DATA-6,
//! `../../../design/sentin8-simul8-simulators-design.md` §2.3).
//!
//! `openfin8` is the open-finance data recipient: it starts a consent through
//! the provider's OAuth ceremony, then reads the provider's public FDX v6
//! surface - accounts, transactions, payment networks - and initiates a money
//! movement. The provider's FDX surface is the outside party this simulator
//! stands in for.
//!
//! This module serves that FDX v6 surface at the provider's own paths
//! (`/fdx/v6/accounts`, `/fdx/v6/accounts/{id}`, `/fdx/v6/accounts/{id}/transactions`,
//! `/fdx/v6/accounts/{id}/payment-networks`, `/fdx/v6/customers`,
//! `/fdx/v6/consents/{id}`, `/fdx/v6/transfers`, `/fdx/v6/payments`,
//! `/fdx/v6/capability`, `/fdx/v6/availability`) with a deterministic seeded
//! customer, and answers a consent-start and consent-revocation, so a sandbox
//! environment runs the recipient journey against the simulator.
//!
//! The field vocabulary is the FDX v6 set the openfin8 core speaks:
//! `accountType`, `accountNumberDisplay`, `accountId`, `currentBalance`,
//! `transactions`, `payment_networks`.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::handlers::{record_simulated, AppState};

/// The FDX spec version the simulator announces.
pub const FDX_VERSION: &str = "6.5";

/// The deterministic seeded customer id.
pub const SEEDED_CUSTOMER_ID: &str = "00000000-0000-0000-0000-0000000000c1";

/// The deterministic seeded account id.
pub const SEEDED_ACCOUNT_ID: &str = "00000000-0000-0000-0000-000000000a01";

/// A seeded FDX account document (the field vocabulary the recipient reads).
#[must_use]
pub fn seeded_account() -> Value {
    json!({
        "accountId": SEEDED_ACCOUNT_ID,
        "accountType": "CHECKING",
        "accountNumberDisplay": "**** **** 0001",
        "status": "OPEN",
        "currency": { "currencyCode": "CAD" },
        "currentBalance": 2500.00,
        "availableBalance": 2500.00,
        "name": "Simulated Chequing",
    })
}

/// A seeded FDX transaction.
#[must_use]
pub fn seeded_transaction(seq: u64) -> Value {
    json!({
        "transactionId": format!("txn-{seq}"),
        "transactionType": "DEBIT",
        "postedTimestamp": "2026-01-01T00:00:00Z",
        "transactionTimestamp": "2026-01-01T00:00:00Z",
        "amount": 10.00,
        "currency": { "currencyCode": "CAD" },
        "description": "Simulated transaction",
        "accountId": SEEDED_ACCOUNT_ID,
        "status": "POSTED",
    })
}

/// The seeded FDX accounts list document.
#[must_use]
pub fn accounts_document() -> Value {
    json!({ "accounts": [seeded_account()] })
}

/// The seeded FDX payment networks document.
#[must_use]
pub fn payment_networks_document() -> Value {
    json!({
        "payment_networks": [{
            "paymentNetwork": "CA_ACSS",
            "transferInAllowed": true,
            "transferOutAllowed": true,
        }],
    })
}

/// The seeded FDX customers document.
#[must_use]
pub fn customers_document() -> Value {
    json!({
        "customers": [{
            "customerId": SEEDED_CUSTOMER_ID,
            "name": { "first": "Avery", "last": "Applicant" },
            "email": "simulated.recipient@example.test",
            "status": "ACTIVE",
        }],
    })
}

/// The consent introspection document.
#[must_use]
pub fn consent_document(consent_id: &str) -> Value {
    json!({
        "consentId": consent_id,
        "customerId": SEEDED_CUSTOMER_ID,
        "status": "ACTIVE",
        "scopes": ["fdx:accountbasic:read", "fdx:accountdetailed:read"],
        "dataClusters": ["Accounts", "Transactions", "Customers"],
        "expiresAt": "2030-01-01T00:00:00Z",
        "createdAt": "2026-01-01T00:00:00Z",
    })
}

/// The capability announcement document.
#[must_use]
pub fn capability_document() -> Value {
    json!({
        "fdxVersion": FDX_VERSION,
        "capabilities": ["accounts", "transactions", "payment-networks", "customers", "consents"],
        "dataClusters": ["Accounts", "Transactions", "Customers"],
    })
}

/// `GET /fdx/v6/accounts` - the seeded FDX accounts list (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/accounts", tag = "fdx",
    responses((status = 200, description = "The seeded accounts list")))]
pub async fn list_accounts(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    let _ = record_simulated(&state, "fdx-provider", json!({ "path": "/fdx/v6/accounts" }), accounts_document(), "served").await;
    Ok(Json(accounts_document()))
}

/// `GET /fdx/v6/accounts/{id}` - one seeded FDX account (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/accounts/{id}", tag = "fdx",
    params(("id" = String, Path, description = "The account id")),
    responses((status = 200, description = "The seeded account")))]
pub async fn get_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    if id != SEEDED_ACCOUNT_ID {
        return Err((StatusCode::NOT_FOUND, format!("account {id} not found")));
    }
    let doc = seeded_account();
    let _ = record_simulated(&state, "fdx-provider", json!({ "account_id": id }), doc.clone(), "served").await;
    Ok(Json(doc))
}

/// `GET /fdx/v6/accounts/{id}/transactions` - the seeded transactions (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/accounts/{id}/transactions", tag = "fdx",
    params(("id" = String, Path, description = "The account id")),
    responses((status = 200, description = "The seeded transactions list")))]
pub async fn get_transactions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    if id != SEEDED_ACCOUNT_ID {
        return Err((StatusCode::NOT_FOUND, format!("account {id} not found")));
    }
    let doc = json!({ "transactions": [seeded_transaction(1)] });
    let _ = record_simulated(&state, "fdx-provider", json!({ "account_id": id }), doc.clone(), "served").await;
    Ok(Json(doc))
}

/// `GET /fdx/v6/accounts/{id}/payment-networks` - the seeded payment networks
/// (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/accounts/{id}/payment-networks", tag = "fdx",
    params(("id" = String, Path, description = "The account id")),
    responses((status = 200, description = "The seeded payment networks")))]
pub async fn get_payment_networks(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    if id != SEEDED_ACCOUNT_ID {
        return Err((StatusCode::NOT_FOUND, format!("account {id} not found")));
    }
    let doc = payment_networks_document();
    let _ = record_simulated(&state, "fdx-provider", json!({ "account_id": id }), doc.clone(), "served").await;
    Ok(Json(doc))
}

/// `GET /fdx/v6/customers` - the seeded FDX customers list (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/customers", tag = "fdx",
    responses((status = 200, description = "The seeded customers list")))]
pub async fn list_customers(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    let _ = record_simulated(&state, "fdx-provider", json!({ "path": "/fdx/v6/customers" }), customers_document(), "served").await;
    Ok(Json(customers_document()))
}

/// `GET /fdx/v6/consents/{id}` - consent introspection (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/consents/{id}", tag = "fdx",
    params(("id" = String, Path, description = "The consent id")),
    responses((status = 200, description = "The consent introspection")))]
pub async fn get_consent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    let doc = consent_document(&id);
    let _ = record_simulated(&state, "fdx-provider", json!({ "consent_id": id }), doc.clone(), "served").await;
    Ok(Json(doc))
}

/// `PUT /fdx/v6/consents/{id}/revocation` - consent revocation (DATA-6).
#[utoipa::path(put, path = "/fdx/v6/consents/{id}/revocation", tag = "fdx",
    params(("id" = String, Path, description = "The consent id")),
    responses((status = 200, description = "The consent was revoked")))]
pub async fn revoke_consent(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    let doc = json!({
        "consentId": id,
        "status": "REVOKED",
        "reason": req.get("reason").and_then(|v| v.as_str()).unwrap_or("USER_ACTION"),
    });
    let _ = record_simulated(&state, "fdx-provider", req, doc.clone(), "revoked").await;
    Ok(Json(doc))
}

/// `POST /fdx/v6/transfers` - initiate a money movement (DATA-6).
///
/// The seeded provider accepts the transfer and answers a transfer id. A scene
/// can reject it.
///
/// # Errors
/// Returns 422 when the scene is unknown.
#[utoipa::path(post, path = "/fdx/v6/transfers", tag = "fdx",
    request_body = serde_json::Value,
    responses((status = 200, description = "The transfer answer"),
              (status = 422, description = "Unknown scene")))]
pub async fn create_transfer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    let scene = req.get("scene").and_then(|v| v.as_str()).unwrap_or("accepted");
    if !["accepted", "rejected"].contains(&scene) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("unknown scene '{scene}': expected accepted or rejected"),
        ));
    }
    let transfer_id = req
        .get("idempotency_key")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::nil().to_string());
    let status = if scene == "accepted" { "ACCEPTED" } else { "REJECTED" };
    let doc = json!({
        "transferId": format!("transfer-{transfer_id}"),
        "status": status,
        "simulated": true,
    });
    let run_id = record_simulated(&state, "fdx-provider", req, doc.clone(), status).await;
    let mut out = doc;
    out["run_id"] = json!(run_id);
    Ok(Json(out))
}

/// `GET /fdx/v6/capability` - the capability announcement (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/capability", tag = "fdx",
    responses((status = 200, description = "The capability announcement")))]
pub async fn capability(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    Ok(Json(capability_document()))
}

/// `GET /fdx/v6/availability` - the availability status (DATA-6).
#[utoipa::path(get, path = "/fdx/v6/availability", tag = "fdx",
    responses((status = 200, description = "The availability status")))]
pub async fn availability(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "fdx-provider").await
    {
        return Err((status, msg));
    }
    Ok(Json(json!({
        "status": "available",
        "description": "the simulator is available",
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seeded_account_carries_the_fdx_vocabulary() {
        let acct = seeded_account();
        assert_eq!(acct["accountType"], "CHECKING");
        assert_eq!(acct["accountNumberDisplay"], "**** **** 0001");
        assert_eq!(acct["currency"]["currencyCode"], "CAD");
    }

    #[test]
    fn the_accounts_document_lists_the_seeded_account() {
        let doc = accounts_document();
        assert_eq!(doc["accounts"].as_array().unwrap().len(), 1);
        assert_eq!(doc["accounts"][0]["accountId"], SEEDED_ACCOUNT_ID);
    }

    #[test]
    fn the_consent_document_reports_an_active_grant() {
        let doc = consent_document("consent-1");
        assert_eq!(doc["status"], "ACTIVE");
        assert_eq!(doc["customerId"], SEEDED_CUSTOMER_ID);
        assert!(doc["scopes"].as_array().unwrap().len() >= 1);
    }

    #[test]
    fn the_capability_announces_the_fdx_version() {
        let doc = capability_document();
        assert_eq!(doc["fdxVersion"], FDX_VERSION);
        assert!(doc["capabilities"].as_array().unwrap().iter().any(|v| v == "accounts"));
    }

    #[test]
    fn the_payment_networks_are_transfer_enabled() {
        let doc = payment_networks_document();
        assert_eq!(doc["payment_networks"][0]["transferInAllowed"], true);
    }
}
