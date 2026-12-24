// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Openbanking
// SPDX-License-Identifier: Apache-2.0

//! # Simul8:Openbanking - the open-finance data recipient outside world
//!
//! Owns the outside party the open-finance vertical's data-recipient journey
//! talks to (design of record §2.3 DATA-6):
//!
//! - the FDX v6 provider surface: accounts, transactions, payment networks,
//!   customers, consent introspection and revocation, transfers, capability and
//!   availability, with a deterministic seeded customer.
//!
//! Design reference: `simul8/DESIGN.md` and
//! `../../../design/sentin8-simul8-simulators-design.md` §2.3.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

/// The FDX v6 recipient journey provider surface (DATA-6).
pub mod fdx;
/// HTTP handlers: state, run recorder and health.
pub mod handlers;
/// OpenAPI spec assembly.
pub mod openapi;
/// Service self-registration declarations.
pub mod registration;
/// Axum state construction and the router.
pub mod server;
