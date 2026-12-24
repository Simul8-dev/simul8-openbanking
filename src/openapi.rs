// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Openbanking
// SPDX-License-Identifier: Apache-2.0

//! OpenAPI spec assembly for Simul8:Openbanking.

use utoipa::OpenApi;

/// The OpenAPI document for this service.
#[derive(OpenApi)]
#[openapi(
    info(title = "Simul8:Openbanking", version = "1.0.0"),
    paths(crate::handlers::health, crate::fdx::list_accounts, crate::fdx::get_account,
        crate::fdx::get_transactions, crate::fdx::get_payment_networks,
        crate::fdx::list_customers, crate::fdx::get_consent, crate::fdx::revoke_consent,
        crate::fdx::create_transfer, crate::fdx::capability, crate::fdx::availability)
)]
pub struct OpenbankingOpenApi;

/// Dump the OpenAPI document as JSON (for the registration printer).
#[must_use]
pub fn dump() -> serde_json::Value {
    serde_json::to_value(OpenbankingOpenApi::openapi()).unwrap_or(serde_json::Value::Null)
}
