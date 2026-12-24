// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Openbanking
// SPDX-License-Identifier: Apache-2.0

//! Simul8:Openbanking - the open-finance data recipient outside world.
//!
//! Design: DESIGN.md; design of record: design/sentin8-simul8-simulators-design.md.

use utoipa::OpenApi;

#[allow(dead_code)]
mod fdx;
mod handlers;
mod openapi;
mod registration;
mod server;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    sentin8::shell::serve(
        sentin8::shell::Sentin8Shell::new("simul8:openbanking", "SIMUL8_OPENBANKING")
            .with_registration(registration::print)
            .with_state(server::build_state)
            .with_own_health()
            .with_router(|router, _state| server::routes(router))
            .with_openapi(openapi::OpenbankingOpenApi::openapi()),
    )
    .await
}
